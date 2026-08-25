#[cfg(target_os = "emscripten")]
pub use emscripten::{Child, ChildStderr, ChildStdin, ChildStdout, Command};
#[cfg(not(target_os = "emscripten"))]
pub use tokio::process::{Child, ChildStderr, ChildStdin, ChildStdout, Command};

/// `rmcp::transport::ConfigureCommandExt`, but implemented for
/// `crate::subprocess::Command` so it exists on every target.
pub trait CommandConfigureExt: Sized {
    fn configure(self, f: impl FnOnce(&mut Self)) -> Self;
}

impl CommandConfigureExt for Command {
    fn configure(mut self, f: impl FnOnce(&mut Self)) -> Self {
        f(&mut self);
        self
    }
}

/// Compile-only `tokio::process` surface for `wasm32-unknown-emscripten`.
///
/// emscripten has no `fork`/`exec`: `std::process::Command::spawn` returns
/// `Unsupported` at runtime, and tokio's `process` feature is disabled there
/// (see Cargo.toml). The builder delegates to `std::process::Command`;
/// `spawn`/`output`/`status` fail with `Unsupported`, and `Child` is
/// uninhabited so everything downstream of a successful spawn is unreachable.
#[cfg(target_os = "emscripten")]
mod emscripten {
    use std::convert::Infallible;
    use std::ffi::OsStr;
    use std::io;
    use std::path::Path;
    use std::pin::Pin;
    use std::process::{ExitStatus, Output, Stdio};
    use std::task::{Context, Poll};
    use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};

    fn unsupported<T>() -> io::Result<T> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "spawning processes is not supported on wasm32-unknown-emscripten",
        ))
    }

    #[derive(Debug)]
    pub struct Command {
        std: std::process::Command,
    }

    impl Command {
        pub fn new(program: impl AsRef<OsStr>) -> Self {
            Self {
                std: std::process::Command::new(program),
            }
        }

        pub fn arg(&mut self, arg: impl AsRef<OsStr>) -> &mut Self {
            self.std.arg(arg);
            self
        }

        pub fn args<I, S>(&mut self, args: I) -> &mut Self
        where
            I: IntoIterator<Item = S>,
            S: AsRef<OsStr>,
        {
            self.std.args(args);
            self
        }

        pub fn env(&mut self, key: impl AsRef<OsStr>, val: impl AsRef<OsStr>) -> &mut Self {
            self.std.env(key, val);
            self
        }

        pub fn envs<I, K, V>(&mut self, vars: I) -> &mut Self
        where
            I: IntoIterator<Item = (K, V)>,
            K: AsRef<OsStr>,
            V: AsRef<OsStr>,
        {
            self.std.envs(vars);
            self
        }

        pub fn env_remove(&mut self, key: impl AsRef<OsStr>) -> &mut Self {
            self.std.env_remove(key);
            self
        }

        pub fn env_clear(&mut self) -> &mut Self {
            self.std.env_clear();
            self
        }

        pub fn current_dir(&mut self, dir: impl AsRef<Path>) -> &mut Self {
            self.std.current_dir(dir);
            self
        }

        pub fn stdin(&mut self, cfg: impl Into<Stdio>) -> &mut Self {
            self.std.stdin(cfg);
            self
        }

        pub fn stdout(&mut self, cfg: impl Into<Stdio>) -> &mut Self {
            self.std.stdout(cfg);
            self
        }

        pub fn stderr(&mut self, cfg: impl Into<Stdio>) -> &mut Self {
            self.std.stderr(cfg);
            self
        }

        pub fn kill_on_drop(&mut self, _kill_on_drop: bool) -> &mut Self {
            self
        }

        pub fn process_group(&mut self, _pgroup: i32) -> &mut Self {
            self
        }

        pub fn spawn(&mut self) -> io::Result<Child> {
            unsupported()
        }

        pub async fn output(&mut self) -> io::Result<Output> {
            unsupported()
        }

        pub async fn status(&mut self) -> io::Result<ExitStatus> {
            unsupported()
        }
    }

    #[derive(Debug)]
    pub struct Child {
        pub stdin: Option<ChildStdin>,
        pub stdout: Option<ChildStdout>,
        pub stderr: Option<ChildStderr>,
        never: Infallible,
    }

    impl Child {
        pub fn id(&self) -> Option<u32> {
            match self.never {}
        }

        pub fn start_kill(&mut self) -> io::Result<()> {
            match self.never {}
        }

        pub async fn kill(&mut self) -> io::Result<()> {
            match self.never {}
        }

        pub async fn wait(&mut self) -> io::Result<ExitStatus> {
            match self.never {}
        }

        pub fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
            match self.never {}
        }

        pub async fn wait_with_output(self) -> io::Result<Output> {
            match self.never {}
        }
    }

    #[derive(Debug)]
    pub enum ChildStdin {}

    #[derive(Debug)]
    pub enum ChildStdout {}

    #[derive(Debug)]
    pub enum ChildStderr {}

    impl AsyncWrite for ChildStdin {
        fn poll_write(
            self: Pin<&mut Self>,
            _cx: &mut Context<'_>,
            _buf: &[u8],
        ) -> Poll<io::Result<usize>> {
            match *self.get_mut() {}
        }

        fn poll_flush(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<io::Result<()>> {
            match *self.get_mut() {}
        }

        fn poll_shutdown(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<io::Result<()>> {
            match *self.get_mut() {}
        }
    }

    impl AsyncRead for ChildStdout {
        fn poll_read(
            self: Pin<&mut Self>,
            _cx: &mut Context<'_>,
            _buf: &mut ReadBuf<'_>,
        ) -> Poll<io::Result<()>> {
            match *self.get_mut() {}
        }
    }

    impl AsyncRead for ChildStderr {
        fn poll_read(
            self: Pin<&mut Self>,
            _cx: &mut Context<'_>,
            _buf: &mut ReadBuf<'_>,
        ) -> Poll<io::Result<()>> {
            match *self.get_mut() {}
        }
    }
}

#[cfg(windows)]
const CREATE_NO_WINDOW_FLAG: u32 = 0x08000000;

#[cfg(target_os = "linux")]
fn configure_parent_death_signal(command: &mut Command) {
    let parent_pid = unsafe { libc::getpid() };

    unsafe {
        command.pre_exec(move || {
            if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM) != 0 {
                return Err(std::io::Error::last_os_error());
            }

            if libc::getppid() != parent_pid {
                return Err(std::io::Error::from_raw_os_error(libc::ESRCH));
            }

            Ok(())
        });
    }
}

pub trait SubprocessExt {
    fn set_no_window(&mut self) -> &mut Self;
}

impl SubprocessExt for Command {
    fn set_no_window(&mut self) -> &mut Self {
        #[cfg(windows)]
        {
            self.creation_flags(CREATE_NO_WINDOW_FLAG);
        }
        self
    }
}

impl SubprocessExt for std::process::Command {
    fn set_no_window(&mut self) -> &mut Self {
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            self.creation_flags(CREATE_NO_WINDOW_FLAG);
        }
        self
    }
}

#[allow(unused_variables)]
pub fn configure_subprocess(command: &mut Command) {
    // Isolate subprocess into its own process group so it does not receive
    // SIGINT when the user presses Ctrl+C in the terminal.
    #[cfg(unix)]
    command.process_group(0);
    #[cfg(target_os = "linux")]
    configure_parent_death_signal(command);
    command.set_no_window();
}
