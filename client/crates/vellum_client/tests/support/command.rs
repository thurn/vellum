//! The child process for the client integration tests.

fn main() -> std::process::ExitCode {
    vellum_client::command::run()
}
