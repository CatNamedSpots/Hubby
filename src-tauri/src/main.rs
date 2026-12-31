use std::process::ExitCode;
use tauri::{WebviewUrl, WebviewWindowBuilder};

const STARTUP_ERROR: &str =
    "Hubby could not open its window. Check your desktop session and try again.";

fn main() -> ExitCode {
    // GTK initialization can panic before Tauri returns a Result. Keep paths
    // out of startup diagnostics and restore the usual hook for the event loop.
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| eprintln!("{STARTUP_ERROR}")));
    launch(std::io::stderr(), || {
        let app = tauri::Builder::default().build(tauri::generate_context!())?;
        WebviewWindowBuilder::new(&app, "main", WebviewUrl::default())
            .title("Hubby")
            .build()?;
        std::panic::set_hook(previous);
        Ok::<_, tauri::Error>(|| app.run(|_, _| {}))
    })
}

// Only enter the event loop after the window exists. Never print backend errors.
fn launch<E, Run: FnOnce()>(
    mut diagnostic: impl std::io::Write,
    create: impl FnOnce() -> Result<Run, E>,
) -> ExitCode {
    match create() {
        Ok(run) => {
            run();
            ExitCode::SUCCESS
        }
        Err(_) => {
            let _ = writeln!(diagnostic, "{STARTUP_ERROR}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_failure_exits_without_running_or_retrying() {
        let mut output = Vec::new();
        let status = launch(&mut output, || Err::<fn(), _>("private backend detail"));
        assert_eq!(status, ExitCode::FAILURE);
        assert_eq!(
            output,
            b"Hubby could not open its window. Check your desktop session and try again.\n"
        );
    }
}
