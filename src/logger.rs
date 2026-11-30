//! The module's log. Every record a crate in the module writes through the
//! `log` crate, wgpu, wgpu-core, wgpu-hal, naga and gpu-allocator among
//! them, goes to the log file while one is open and the record is at the
//! file's level or above, one line each. Every error and warning is also
//! kept for the next Wgpu cmdlet, in whichever runspace runs one first, to
//! write as a PowerShell warning, whether a file is open or not. An error
//! reaches the disk before the call that logged it returns, so a crash of
//! the process or of the system keeps it.
//!
//! `$env:WGPU_LOG` and `$env:WGPU_LOG_LEVEL` name the file and its level at
//! each import of the module, and Set-WgpuLog opens, changes and closes
//! it. The logger is one static the `log` crate calls from any thread; the
//! open file is swapped whole, with no lock.

use std::fs::{File, OpenOptions};
use std::io::Write as _;
use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use arc_swap::ArcSwapOption;
use pwrs::prelude::*;

use crate::error::{invalid, unresolved};

/// The least severe records a log file takes; each level takes its own
/// records and those of every level above it.
#[psenum(name = "Wgpu.LogLevel")]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum LogLevel {
    /// Errors alone.
    Error,
    /// Errors and warnings.
    Warn,
    /// Errors, warnings and what the crates report of their work, such as
    /// each adapter wgpu finds.
    Info,
    /// What Info takes, and the details the crates give for working out a
    /// problem.
    Debug,
    /// Every record, the trace of each call into wgpu included: the default.
    #[default]
    Trace,
}

impl LogLevel {
    const ALL: [LogLevel; 5] = [LogLevel::Error, LogLevel::Warn, LogLevel::Info, LogLevel::Debug, LogLevel::Trace];

    /// The `log` crate's filter that takes what this level takes.
    fn filter(self) -> log::LevelFilter {
        match self {
            LogLevel::Error => log::LevelFilter::Error,
            LogLevel::Warn => log::LevelFilter::Warn,
            LogLevel::Info => log::LevelFilter::Info,
            LogLevel::Debug => log::LevelFilter::Debug,
            LogLevel::Trace => log::LevelFilter::Trace,
        }
    }

    /// The level `text` names, in any case, with space around it allowed.
    fn parse(text: &str) -> Option<LogLevel> {
        let text = text.trim();
        Self::ALL.into_iter().find(|level| format!("{level:?}").eq_ignore_ascii_case(text))
    }
}

/// An open log file and the least severe level it takes.
struct Sink {
    file: File,
    /// The file's full path, as the header line and the warnings name it.
    path: String,
    level: LogLevel,
    /// Whether a write or a flush has failed, so the failure is warned of
    /// once.
    failed: AtomicBool,
}

impl Sink {
    /// Opens `path`, made if it does not exist, to add records after what
    /// it holds, and writes a line naming the module, the level and the
    /// process.
    fn open(path: &Path, level: LogLevel) -> PsResult<Sink> {
        let file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .map_err(|e| PsError::new(ErrorCategory::WriteError, "WgpuLog", format!("the log file {} cannot be opened: {e}", path.display())))?;
        let sink = Sink { file, path: path.display().to_string(), level, failed: AtomicBool::new(false) };
        let opened = format!("Wgpu {} logs at level {level:?} in process {}", env!("CARGO_PKG_VERSION"), std::process::id());
        sink.write_line(log::Level::Info, "wgpu_pwsh", &opened);
        Ok(sink)
    }

    fn takes(&self, level: log::Level) -> bool {
        level <= self.level.filter()
    }

    /// Writes one record as one line in a single write, which a file
    /// opened to append adds whole, so the records of several threads never
    /// interleave. An error is flushed to the disk before this returns.
    fn write_line(&self, level: log::Level, target: &str, message: &str) {
        let line = format_line(SystemTime::now(), thread_id(), level, target, message);
        let written = (&self.file).write_all(line.as_bytes()).and_then(|()| if level == log::Level::Error { self.file.sync_data() } else { Ok(()) });
        if let Err(e) = written {
            self.report(&e);
        }
    }

    /// Warns on the next cmdlet, the first time only, that the file failed
    /// to take a record.
    fn report(&self, e: &std::io::Error) {
        if !self.failed.swap(true, Ordering::Relaxed) {
            PENDING.keep(format!("the log file {} cannot be written: {e}; records after this one may be missing from it", self.path));
        }
    }
}

/// One record as the log file holds it: the UTC time to the microsecond,
/// the level, the thread, the module path of the code that logged it, and
/// the message, whose later lines are indented four spaces.
fn format_line(at: SystemTime, thread: u64, level: log::Level, target: &str, message: &str) -> String {
    let mut line = format!("{} {level:<5} thread {thread} {target}: ", utc_stamp(at));
    line.reserve(message.len() + 1);
    for (i, part) in message.split('\n').enumerate() {
        if i > 0 {
            line.push_str("\n    ");
        }
        line.push_str(part.strip_suffix('\r').unwrap_or(part));
    }
    line.push('\n');
    line
}

/// `at` as an RFC 3339 UTC time to the microsecond, such as
/// `2026-11-30T04:33:16.123456Z`, or, from a clock set before the Unix
/// epoch, how long before it.
fn utc_stamp(at: SystemTime) -> String {
    let since = match at.duration_since(UNIX_EPOCH) {
        Ok(since) => since,
        Err(before) => return format!("{:.6}s before the Unix epoch", before.duration().as_secs_f64()),
    };
    let seconds = since.as_secs();
    let (year, month, day) = civil_from_days((seconds / 86_400) as i64);
    let of_day = seconds % 86_400;
    format!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:06}Z", of_day / 3_600, of_day / 60 % 60, of_day % 60, since.subsec_micros())
}

/// The Gregorian date `days` days after the Unix epoch, by Howard
/// Hinnant's `civil_from_days`.
fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let of_era = z.rem_euclid(146_097);
    let year_of_era = (of_era - of_era / 1_460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * of_year + 2) / 153;
    let day = (of_year - (153 * shifted_month + 2) / 5 + 1) as u32;
    let month = (if shifted_month < 10 { shifted_month + 3 } else { shifted_month - 9 }) as u32;
    (year_of_era + era * 400 + i64::from(month <= 2), month, day)
}

#[cfg(windows)]
#[link(name = "kernel32")]
unsafe extern "system" {
    safe fn GetCurrentThreadId() -> u32;
}

#[cfg(target_os = "linux")]
unsafe extern "C" {
    safe fn gettid() -> i32;
}

#[cfg(target_os = "freebsd")]
unsafe extern "C" {
    safe fn pthread_getthreadid_np() -> i32;
}

#[cfg(target_os = "macos")]
unsafe extern "C" {
    fn pthread_threadid_np(thread: *mut std::ffi::c_void, id: *mut u64) -> i32;
}

/// The calling thread's id as the operating system numbers it, the number
/// a debugger, a crash dump and the system's own tools show; 0 on a system
/// the module does not build for.
fn thread_id() -> u64 {
    #[cfg(windows)]
    let id = u64::from(GetCurrentThreadId());
    #[cfg(target_os = "linux")]
    let id = gettid() as u64;
    #[cfg(target_os = "freebsd")]
    let id = pthread_getthreadid_np() as u64;
    #[cfg(target_os = "macos")]
    let id = {
        let mut id = 0u64;
        // SAFETY: a null thread asks for the calling thread's id, written
        // to a u64 that lives across the call.
        unsafe { pthread_threadid_np(std::ptr::null_mut(), &mut id) };
        id
    };
    #[cfg(not(any(windows, target_os = "linux", target_os = "freebsd", target_os = "macos")))]
    let id = 0;
    id
}

/// The most errors and warnings kept for the next cmdlet; those after it
/// are counted, and the log file keeps them all.
const PENDING_MAX: usize = 100;

/// The errors and warnings no Wgpu cmdlet has written yet, oldest first.
struct Pending {
    list: ArcSwapOption<Vec<String>>,
    /// How many arrived while the list was full.
    dropped: AtomicUsize,
}

impl Pending {
    const fn new() -> Self {
        Pending { list: ArcSwapOption::const_empty(), dropped: AtomicUsize::new(0) }
    }

    /// Keeps `text` for the next cmdlet, or counts it when the list is full.
    fn keep(&self, text: String) {
        let before = self.list.rcu(|list| match list {
            Some(full) if full.len() >= PENDING_MAX => Some(Arc::clone(full)),
            Some(list) => {
                let mut next = Vec::clone(list);
                next.push(text.clone());
                Some(Arc::new(next))
            }
            None => Some(Arc::new(vec![text.clone()])),
        });
        if before.is_some_and(|full| full.len() >= PENDING_MAX) {
            self.dropped.fetch_add(1, Ordering::Relaxed);
        }
    }

    fn is_empty(&self) -> bool {
        self.list.load().is_none() && self.dropped.load(Ordering::Relaxed) == 0
    }

    /// Takes every kept message, and the count of those that did not fit.
    fn take(&self) -> (Vec<String>, usize) {
        let kept = match self.list.swap(None) {
            Some(list) => Arc::unwrap_or_clone(list),
            None => Vec::new(),
        };
        (kept, self.dropped.swap(0, Ordering::Relaxed))
    }
}

static PENDING: Pending = Pending::new();
/// The open log file.
static SINK: ArcSwapOption<Sink> = ArcSwapOption::const_empty();
/// Whether this copy of the library is the process's logger.
static INSTALLED: AtomicBool = AtomicBool::new(false);

/// The logger the `log` crate calls with every record.
struct ModuleLog;

static LOGGER: ModuleLog = ModuleLog;

impl log::Log for ModuleLog {
    fn enabled(&self, metadata: &log::Metadata<'_>) -> bool {
        metadata.level() <= log::Level::Warn || SINK.load().as_ref().is_some_and(|sink| sink.takes(metadata.level()))
    }

    fn log(&self, record: &log::Record<'_>) {
        let level = record.level();
        let sink = SINK.load();
        let file = sink.as_ref().filter(|sink| sink.takes(level));
        let warn = level <= log::Level::Warn;
        if file.is_none() && !warn {
            return;
        }
        let message = record.args().to_string();
        if let Some(file) = file {
            file.write_line(level, record.target(), &message);
        }
        if warn && !file_only(record.target(), &message) {
            PENDING.keep(warning_text(level, record.target(), &message));
        }
    }

    fn flush(&self) {
        if let Some(sink) = SINK.load().as_ref()
            && let Err(e) = (&sink.file).flush()
        {
            sink.report(&e);
        }
    }
}

/// The module and the start of the message of wgpu-core's advice against
/// MAPPABLE_PRIMARY_BUFFERS on a discrete GPU, which it gives each time
/// such a device is requested with that feature, as every Wgpu device is.
/// Enabling the feature costs nothing while no buffer both maps and does
/// other work, so the log file takes the advice and no PowerShell warning
/// carries it.
const MAPPABLE_ADVICE: (&str, &str) = ("wgpu_core::instance", "Feature MAPPABLE_PRIMARY_BUFFERS enabled on a discrete gpu");

/// Whether a warning goes to the log file alone: wgpu-core's advice against
/// MAPPABLE_PRIMARY_BUFFERS, and nothing else.
fn file_only(target: &str, message: &str) -> bool {
    target == MAPPABLE_ADVICE.0 && message.starts_with(MAPPABLE_ADVICE.1)
}

/// An error or a warning as the PowerShell warning that carries it.
fn warning_text(level: log::Level, target: &str, message: &str) -> String {
    match level {
        log::Level::Error => format!("{target} reports an error: {message}"),
        _ => format!("{target}: {message}"),
    }
}

/// Has the `log` crate call the logger for every level the file or the
/// warnings take, and for no other.
fn apply_max_level() {
    if INSTALLED.load(Ordering::Acquire) {
        let file = SINK.load().as_ref().map_or(log::LevelFilter::Off, |sink| sink.level.filter());
        log::set_max_level(file.max(log::LevelFilter::Warn));
    }
}

/// Opens `path` as the log file at `level`, in place of the one open now;
/// the same file at the same level is left open as it is.
fn start(path: &Path, level: LogLevel) -> PsResult<()> {
    let path = std::path::absolute(path).map_err(|e| PsError::new(ErrorCategory::WriteError, "WgpuLog", format!("the log file {} cannot be opened: {e}", path.display())))?;
    if let Some(open) = SINK.load().as_ref()
        && open.level == level
        && Path::new(&open.path) == path
    {
        return Ok(());
    }
    let sink = Sink::open(&path, level)?;
    SINK.store(Some(Arc::new(sink)));
    apply_max_level();
    Ok(())
}

/// Closes the log file; errors and warnings still reach the next cmdlet.
fn stop() {
    SINK.store(None);
    apply_max_level();
}

/// Closes the log file and stops taking records, as the last import of the
/// module in the process is removed.
pub(crate) fn close() {
    SINK.store(None);
    if INSTALLED.load(Ordering::Acquire) {
        log::set_max_level(log::LevelFilter::Off);
    }
}

/// Makes the module's logger the process's as the module is first loaded.
/// A logger something else in the library set first is left in place, and
/// the next Wgpu cmdlet warns that the module's records go to it.
#[on_load]
pub(crate) fn install_logger() -> PsResult<()> {
    if !INSTALLED.load(Ordering::Acquire) {
        if log::set_logger(&LOGGER).is_ok() {
            INSTALLED.store(true, Ordering::Release);
        } else {
            PENDING.keep("another logger was set in this process before Wgpu's, so wgpu's records go to it, and Set-WgpuLog and $env:WGPU_LOG write nothing".to_string());
        }
    }
    apply_max_level();
    Ok(())
}

/// Opens the log file `$env:WGPU_LOG` names, at the level
/// `$env:WGPU_LOG_LEVEL` names or at Trace, at each import of the module.
/// With no `$env:WGPU_LOG` the log is left as it is. A file that cannot be
/// opened, or a level that is none of the five, is warned of by the next
/// Wgpu cmdlet, since an import has no pipeline to warn on.
#[on_import]
pub(crate) fn read_log_environment() -> PsResult<()> {
    let Some(path) = std::env::var_os("WGPU_LOG").filter(|path| !path.is_empty()) else {
        return Ok(());
    };
    let level = match std::env::var("WGPU_LOG_LEVEL") {
        Ok(text) if !text.trim().is_empty() => match LogLevel::parse(&text) {
            Some(level) => level,
            None => {
                PENDING.keep(format!("$env:WGPU_LOG_LEVEL is {text}, which is none of Error, Warn, Info, Debug and Trace, so the log takes Trace"));
                LogLevel::Trace
            }
        },
        _ => LogLevel::Trace,
    };
    if let Err(e) = start(Path::new(&path), level) {
        PENDING.keep(e.message);
    }
    Ok(())
}

/// Writes every error and warning kept since a Wgpu cmdlet last did, oldest
/// first, as warnings of `out`. Every Wgpu cmdlet calls it as it begins.
pub(crate) fn deliver(out: &impl Streams) -> PsResult<()> {
    if PENDING.is_empty() {
        return Ok(());
    }
    let (kept, dropped) = PENDING.take();
    for text in &kept {
        out.warning(text)?;
    }
    if dropped > 0 {
        out.warning(&format!("{dropped} more errors and warnings came after these; a log file opened with Set-WgpuLog keeps every one"))?;
    }
    Ok(())
}

/// Opens, changes or closes the module's log file.
///
/// The file takes every record wgpu, wgpu-core, wgpu-hal, naga and the
/// module's other crates write at -Level or above, one line each, after
/// what the file already holds: the UTC time, the level, the thread's id as
/// the system numbers it, the code that wrote the record, and its message.
/// An error is on the disk before the call that logged it returns, so a
/// crash keeps it. Errors and warnings also appear as PowerShell warnings
/// on the next Wgpu cmdlet, whether a file is open or not.
/// $env:WGPU_LOG and $env:WGPU_LOG_LEVEL open the file as the module is
/// imported.
///
/// # Examples
/// Set-WgpuLog -Path ./wgpu.log
/// Set-WgpuLog -Path ./wgpu.log -Level Warn
/// Set-WgpuLog -Off
#[cmdlet(verb = "Set", noun = "WgpuLog", alias = ["Set-GpuLog"], help_uri = "https://variably-constant.github.io/Wgpu/docs/reference/powershell/device-cmdlets/#set-wgpulog", default_parameter_set = "Path")]
#[derive(Default)]
pub struct SetWgpuLog {
    /// The file to write the log to, made if it does not exist; records go
    /// after what it holds.
    #[param(mandatory, position = 0, set = "Path")]
    pub path: String,
    /// The least severe records the file takes; Trace, every record, when
    /// omitted.
    #[param(set = "Path", attribute(type = "System.Management.Automation.PSDefaultValueAttribute", named(Help = "Trace")))]
    pub level: Option<LogLevel>,
    /// Closes the log file.
    #[param(mandatory, set = "Off")]
    pub off: bool,
}

impl Cmdlet for SetWgpuLog {
    fn begin(&mut self, ps: &Pipeline<'_>) -> PsResult<()> {
        deliver(ps)
    }

    fn process(&mut self, ps: &Pipeline<'_>) -> PsResult<()> {
        if self.off {
            stop();
            return Ok(());
        }
        let resolved = ps.resolve_path(&self.path, true).map_err(|e| unresolved("WgpuLog", e))?;
        let file = resolved.into_iter().next().ok_or_else(|| invalid("WgpuLog", format!("{} names no file", self.path)))?;
        let level = match self.level {
            Some(level) => level,
            None => LogLevel::Trace,
        };
        start(Path::new(&file), level)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    /// A file in the temporary folder no other test uses.
    fn scratch_file(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("wgpu-logger-{}-{name}.log", std::process::id()))
    }

    #[test]
    fn stamps_utc_time_to_the_microsecond() {
        assert_eq!(utc_stamp(UNIX_EPOCH), "1970-01-01T00:00:00.000000Z");
        assert_eq!(utc_stamp(UNIX_EPOCH + Duration::from_secs(951_782_400)), "2000-02-29T00:00:00.000000Z");
        assert_eq!(utc_stamp(UNIX_EPOCH + Duration::from_micros(1_000_000_000_123_456)), "2001-09-09T01:46:40.123456Z");
        assert_eq!(utc_stamp(UNIX_EPOCH + Duration::from_secs(4_107_542_400)), "2100-03-01T00:00:00.000000Z");
        assert_eq!(utc_stamp(UNIX_EPOCH - Duration::from_millis(1_500)), "1.500000s before the Unix epoch");
    }

    #[test]
    fn reads_a_level_in_any_case() {
        assert_eq!(LogLevel::parse("warn"), Some(LogLevel::Warn));
        assert_eq!(LogLevel::parse(" TRACE "), Some(LogLevel::Trace));
        assert_eq!(LogLevel::parse("Error"), Some(LogLevel::Error));
        assert_eq!(LogLevel::parse("verbose"), None);
        assert_eq!(LogLevel::parse(""), None);
    }

    #[test]
    fn writes_a_record_as_one_line_with_later_lines_indented() {
        let line = format_line(UNIX_EPOCH, 42, log::Level::Warn, "wgpu_hal::vulkan", "first\r\nsecond\nthird");
        assert_eq!(line, "1970-01-01T00:00:00.000000Z WARN  thread 42 wgpu_hal::vulkan: first\n    second\n    third\n");
    }

    #[test]
    fn keeps_a_hundred_warnings_and_counts_the_rest() {
        let pending = Pending::new();
        assert!(pending.is_empty());
        for i in 0..=PENDING_MAX {
            pending.keep(format!("warning {i}"));
        }
        assert!(!pending.is_empty());
        let (kept, dropped) = pending.take();
        assert_eq!(kept.len(), PENDING_MAX);
        assert_eq!(kept[0], "warning 0");
        assert_eq!(dropped, 1);
        assert!(pending.is_empty());
        assert_eq!(pending.take(), (Vec::new(), 0));
    }

    #[test]
    fn a_file_takes_its_level_and_above_after_what_it_holds() {
        let path = scratch_file("levels");
        std::fs::write(&path, "held already\n").expect("the test's log file is written");
        let sink = Sink::open(&path, LogLevel::Warn).expect("the test's log file opens");
        assert!(sink.takes(log::Level::Error));
        assert!(sink.takes(log::Level::Warn));
        assert!(!sink.takes(log::Level::Info));
        sink.write_line(log::Level::Error, "wgpu_core::device", "lost");
        drop(sink);
        let text = std::fs::read_to_string(&path).expect("the test's log file reads back");
        std::fs::remove_file(&path).expect("the test's log file is removed");
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 3, "{text}");
        assert_eq!(lines[0], "held already");
        assert!(lines[1].contains(" INFO  thread ") && lines[1].contains(" wgpu_pwsh: Wgpu ") && lines[1].contains("logs at level Warn in process"), "{}", lines[1]);
        assert!(lines[2].contains(" ERROR thread ") && lines[2].ends_with(" wgpu_core::device: lost"), "{}", lines[2]);
    }

    #[test]
    fn a_file_that_cannot_be_opened_is_an_error_naming_it() {
        let path = scratch_file("missing-folder").join("wgpu.log");
        let e = Sink::open(&path, LogLevel::Trace).err().expect("a file in a folder that does not exist opened");
        assert_eq!(e.error_id, "WgpuLog");
        assert!(e.message.starts_with(&format!("the log file {} cannot be opened: ", path.display())), "{}", e.message);
    }

    #[test]
    fn names_the_thread_as_the_system_numbers_it() {
        let here = thread_id();
        let there = std::thread::spawn(thread_id).join().expect("the test's thread returns its id");
        assert_ne!(here, 0);
        assert_ne!(here, there);
    }

    #[test]
    fn leaves_wgpu_cores_mappable_advice_to_the_file_alone() {
        let source = include_str!("../vendor/wgpu-core/src/instance.rs").replace('\r', "");
        assert!(source.contains(&format!("log::warn!(\n                \"{}. \\", MAPPABLE_ADVICE.1)), "wgpu-core's src/instance.rs no longer gives the advice in these words");
        assert!(file_only("wgpu_core::instance", "Feature MAPPABLE_PRIMARY_BUFFERS enabled on a discrete gpu. This is a massive performance footgun and likely not what you wanted"));
        assert!(!file_only("wgpu_core::instance", "Adapter lost"));
        assert!(!file_only("wgpu_core::device", "Feature MAPPABLE_PRIMARY_BUFFERS enabled on a discrete gpu."));
    }

    /// Set in the child process `an_error_is_in_the_file_of_a_process_killed_after_it`
    /// starts: the log file the child logs its error to.
    const KILLED_CHILD: &str = "WGPU_PWSH_TEST_LOG_THEN_WAIT";
    /// What the child prints once it has logged, at the end of the line
    /// the test harness began with the test's name.
    const CHILD_LOGGED: &str = "wgpu-pwsh test child logged its error";

    #[test]
    fn an_error_is_in_the_file_of_a_process_killed_after_it() {
        if let Some(path) = std::env::var_os(KILLED_CHILD) {
            log::set_logger(&LOGGER).expect("the child process sets no other logger");
            INSTALLED.store(true, Ordering::Release);
            start(Path::new(&path), LogLevel::Error).expect("the child's log file opens");
            log::error!(target: "wgpu_hal::dx12::device", "Wait failed!");
            println!("{CHILD_LOGGED}");
            std::io::stdout().flush().expect("the child's stdout takes its line");
            std::thread::sleep(Duration::from_secs(120));
            return;
        }
        use std::io::BufRead;
        let path = scratch_file("killed");
        let mut child = std::process::Command::new(std::env::current_exe().expect("the test binary has a path"))
            .args(["--exact", "logger::tests::an_error_is_in_the_file_of_a_process_killed_after_it", "--nocapture", "--test-threads", "1"])
            .env(KILLED_CHILD, &path)
            .stdout(std::process::Stdio::piped())
            .spawn()
            .expect("the test binary starts again as the child");
        let stdout = child.stdout.take().expect("the child's stdout is piped");
        let mut logged = false;
        for line in std::io::BufReader::new(stdout).lines() {
            if line.expect("the child's stdout reads").ends_with(CHILD_LOGGED) {
                logged = true;
                break;
            }
        }
        child.kill().expect("the child is killed");
        child.wait().expect("the killed child is waited for");
        assert!(logged, "the child ended before it logged");
        let text = std::fs::read_to_string(&path).expect("the killed child's log file reads");
        std::fs::remove_file(&path).expect("the killed child's log file is removed");
        assert!(text.lines().any(|line| line.contains(" ERROR thread ") && line.ends_with(" wgpu_hal::dx12::device: Wait failed!")), "{text}");
    }

    #[test]
    fn every_cmdlet_writes_the_kept_warnings_as_it_begins() {
        const BEGIN: &str = "    fn begin(&mut self, ps: &Pipeline<'_>) -> PsResult<()> {\n";
        let mut folders = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
        let (mut declared, mut implemented, mut silent) = (0, 0, Vec::new());
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(&folder).expect("a source folder is listed") {
                let path = entry.expect("a source folder's entry is read").path();
                if path.is_dir() {
                    folders.push(path);
                    continue;
                }
                if path.extension().is_none_or(|extension| extension != "rs") {
                    continue;
                }
                let text = std::fs::read_to_string(&path).expect("a source file is read").replace('\r', "");
                declared += text.matches("\n#[cmdlet(").count();
                for (at, _) in text.match_indices("\nimpl Cmdlet for ") {
                    implemented += 1;
                    let block = &text[at + 1..];
                    let block = &block[..block.find("\n}\n").expect("an impl block ends")];
                    let first = block.split_once(BEGIN).map(|(_, body)| body.lines().next().unwrap_or("").trim());
                    if !matches!(first, Some("crate::logger::deliver(ps)" | "deliver(ps)" | "crate::logger::deliver(ps)?;" | "deliver(ps)?;")) {
                        silent.push(format!("{}: {}", path.display(), block.lines().next().unwrap_or("")));
                    }
                }
            }
        }
        assert_eq!(declared, implemented, "every #[cmdlet] has an impl Cmdlet");
        assert!(implemented >= 44, "the scan found {implemented} cmdlets");
        assert!(silent.is_empty(), "cmdlets whose begin does not start by writing the kept warnings:\n{}", silent.join("\n"));
    }

    #[test]
    fn an_error_warning_says_it_is_an_error() {
        assert_eq!(warning_text(log::Level::Error, "wgpu_hal::dx12", "Wait failed!"), "wgpu_hal::dx12 reports an error: Wait failed!");
        assert_eq!(warning_text(log::Level::Warn, "naga::front", "unused"), "naga::front: unused");
    }
}
