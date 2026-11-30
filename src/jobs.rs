//! -AsJob: the work of a cmdlet's invocation on a job's thread. A cmdlet
//! makes each record's work on the pipeline thread, where paths resolve and
//! the session's default device is found, and hands it to [`Jobs::run`].
//! Without -AsJob the work runs there. With it the first record starts one
//! job, which takes the records in order and ends once the invocation's
//! input has.

use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::time::Duration;

use pwrs::prelude::*;

use crate::tasks::Interrupt;

/// How long a job waits for its next record before it looks for a stop.
const STOP_POLL: Duration = Duration::from_millis(50);

/// The work one record asks for, holding all it needs, so it runs on the
/// pipeline thread or on a job's.
pub(crate) trait Work: Send + 'static {
    fn run<O: Streams + Interrupt>(self, out: &O) -> PsResult<()>;
}

/// The job of an invocation given -AsJob: where its records go, once the
/// first has started it.
pub(crate) struct Jobs<W> {
    records: Option<Sender<W>>,
    started: bool,
}

impl<W> Default for Jobs<W> {
    fn default() -> Self {
        Jobs { records: None, started: false }
    }
}

impl<W: Work> Jobs<W> {
    /// Runs `work` here, or with -AsJob sends it to the invocation's job,
    /// which the first record starts and writes to the pipeline. A job that
    /// has ended takes no more records.
    pub(crate) fn run(&mut self, ps: &Pipeline<'_>, work: W) -> PsResult<()> {
        if !ps.as_job()? {
            return work.run(ps);
        }
        if !self.started {
            self.started = true;
            let (records, received) = channel();
            let job = ps.start_job(None, move |job| drain(&received, job))?;
            self.records = Some(records);
            ps.write_object(&job)?;
        }
        if let Some(records) = &self.records
            && records.send(work).is_err()
        {
            self.records = None;
        }
        Ok(())
    }

    /// Closes the job's input, so it ends once it has run what it was sent.
    pub(crate) fn end(&mut self) {
        self.records = None;
    }
}

/// Runs `records` in order until their sender closes or a stop is
/// requested. A record's error is an error record of the job and the next
/// record goes on, as without -AsJob. A terminating one ends the job, and
/// after a stop the job ends Stopped whatever its work returns.
fn drain<W: Work>(records: &Receiver<W>, job: &JobContext) -> PsResult<()> {
    loop {
        if job.stopping() {
            return Ok(());
        }
        match records.recv_timeout(STOP_POLL) {
            Ok(work) => match work.run(job) {
                Ok(()) => {}
                Err(e) if e.terminating || job.stopping() => return Err(e),
                Err(e) => job.write_error(&e)?,
            },
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return Ok(()),
        }
    }
}
