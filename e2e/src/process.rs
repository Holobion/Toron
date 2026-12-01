use crate::error::E2eError;
use nix::{
    sys::signal::{Signal, killpg},
    unistd::Pid,
};
use std::{
    os::unix::process::CommandExt,
    process::{Child, Command, ExitStatus, Stdio},
    thread,
    time::{Duration, Instant},
};

const GRACEFUL_STOP_TIMEOUT: Duration = Duration::from_secs(3);
const STOP_POLL_INTERVAL: Duration = Duration::from_millis(50);

/// A child process running in its own process group.
///
/// Dropping the guard stops the whole group and blocks the calling thread for up to 3 seconds,
/// so it must be dropped on a multi-threaded Tokio runtime.
#[derive(Debug)]
pub struct ProcessGuard {
    program: String,
    child: Child,
}

impl ProcessGuard {
    /// Spawns `command` in a new process group, discarding its standard input and keeping its output on the test's stderr.
    ///
    /// Returns an [`E2eError::ProcessStart`] when the program cannot be started (for example, when it is not installed).
    pub fn spawn(mut command: Command) -> Result<Self, E2eError> {
        let program = command.get_program().to_string_lossy().into_owned();
        let child = command
            .process_group(0)
            .stdin(Stdio::null())
            .stdout(Stdio::inherit())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(|source| E2eError::ProcessStart {
                program: program.clone(),
                source,
            })?;
        Ok(Self { program, child })
    }

    /// Returns the name of the program this guard runs.
    pub fn program(&self) -> &str {
        &self.program
    }

    /// Returns the exit status if the process has already exited, or `None` while it is still running.
    pub fn exit_status(&mut self) -> Option<ExitStatus> {
        self.child.try_wait().ok().flatten()
    }

    fn signal_group(&self, signal: Signal) {
        if let Ok(raw_pid) = i32::try_from(self.child.id()) {
            let _ = killpg(Pid::from_raw(raw_pid), signal);
        }
    }

    fn wait_for_exit(&mut self, timeout: Duration) {
        let deadline = Instant::now() + timeout;
        while self.exit_status().is_none() && Instant::now() < deadline {
            thread::sleep(STOP_POLL_INTERVAL);
        }
    }
}

impl Drop for ProcessGuard {
    fn drop(&mut self) {
        self.signal_group(Signal::SIGTERM);
        self.wait_for_exit(GRACEFUL_STOP_TIMEOUT);
        self.signal_group(Signal::SIGKILL);
        if let Err(error) = self.child.wait() {
            eprintln!("could not stop {}: {error}", self.program);
        }
    }
}
