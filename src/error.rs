//! The error records the module raises, and how a cmdlet finds the files
//! it reads and goes on past one that fails.

use std::any::Any;
use std::fmt::Display;
use std::path::Path;

use pwrs::prelude::*;

/// The .NET exception an argument the call cannot take reaches PowerShell as.
const ARGUMENT_EXCEPTION: &str = "System.ArgumentException";
/// The .NET exception something named that does not exist reaches PowerShell as.
const NOT_FOUND_EXCEPTION: &str = "System.Management.Automation.ItemNotFoundException";
/// The .NET exception a call the object's state does not allow reaches PowerShell as.
const INVALID_OPERATION_EXCEPTION: &str = "System.InvalidOperationException";

/// An argument the call cannot take, raised as an ArgumentException.
pub(crate) fn invalid(id: &'static str, message: impl Into<String>) -> PsError {
    PsError::new(ErrorCategory::InvalidArgument, id, message.into()).with_exception(ARGUMENT_EXCEPTION)
}

/// Something the caller named that does not exist, raised as an
/// ItemNotFoundException.
pub(crate) fn not_found(id: &'static str, message: impl Into<String>) -> PsError {
    PsError::new(ErrorCategory::ObjectNotFound, id, message.into()).with_exception(NOT_FOUND_EXCEPTION)
}

/// A call the object's state does not allow, raised as an
/// InvalidOperationException.
pub(crate) fn invalid_operation(id: &'static str, message: impl Into<String>) -> PsError {
    PsError::new(ErrorCategory::InvalidOperation, id, message.into()).with_exception(INVALID_OPERATION_EXCEPTION)
}

/// An error the GPU, its driver or wgpu raised when `what` failed.
pub(crate) fn device_error(id: &'static str, what: &str, e: impl Display) -> PsError {
    PsError::new(ErrorCategory::DeviceError, id, format!("{what}: {e}"))
}

/// The message a panic carried, as `panic!` and a failed assertion give
/// one. The module's own threads report it with the error they raise,
/// since nothing prints a panic once PWRS has loaded the module.
pub(crate) fn panic_text(payload: Box<dyn Any + Send>) -> String {
    if let Some(text) = payload.downcast_ref::<&str>() {
        (*text).to_string()
    } else if let Some(text) = payload.downcast_ref::<String>() {
        text.clone()
    } else {
        "a panic that carried no message".to_string()
    }
}

/// A path PowerShell could not resolve, raised as `id` with PowerShell's
/// own reason, such as "Cannot find path '...' because it does not
/// exist."; a stopped pipeline stays the error it is.
pub(crate) fn unresolved(id: &'static str, e: PsError) -> PsError {
    if e.category == ErrorCategory::OperationStopped {
        return e;
    }
    let reason = e.message.split_once(": ").filter(|(kind, _)| kind.ends_with("Exception")).map_or(e.message.as_str(), |(_, rest)| rest);
    PsError::new(ErrorCategory::ObjectNotFound, id, reason).with_exception(NOT_FOUND_EXCEPTION)
}

/// The files a cmdlet's -Path or -LiteralPath names. A -Path wildcard
/// names every file it matches; a -LiteralPath names one file as written,
/// wildcard characters included, and may be a path a provider qualifies,
/// as the PSPath Get-ChildItem pipes is. A path that names no file is
/// raised as `id` with PowerShell's reason, the same for both.
pub(crate) fn input_files(ps: &Pipeline<'_>, path: &str, literal: bool, id: &'static str) -> PsResult<Vec<String>> {
    let files = ps.resolve_path(path, literal).map_err(|e| unresolved(id, e))?;
    if files.is_empty() {
        return Err(not_found(id, format!("{path} names no file")));
    }
    if literal {
        for file in &files {
            match Path::new(file).try_exists() {
                Ok(true) => {}
                Ok(false) => return Err(not_found(id, format!("Cannot find path '{file}' because it does not exist."))),
                Err(e) => return Err(not_found(id, format!("{file} cannot be read: {e}"))),
            }
        }
    }
    Ok(files)
}

/// Runs `each` on every file in turn. A file `each` fails on is written to
/// the error stream of `out`, a pipeline or a job, and the files after it
/// still run; a stop, or an error that ends the call, ends the loop.
pub(crate) fn for_each_file(out: &impl Streams, files: Vec<String>, mut each: impl FnMut(String) -> PsResult<()>) -> PsResult<()> {
    for file in files {
        if out.stopping() {
            break;
        }
        if let Err(e) = each(file) {
            if e.terminating || e.category == ErrorCategory::OperationStopped {
                return Err(e);
            }
            out.write_error(&e)?;
        }
    }
    Ok(())
}
