mod audit;
mod model;
mod checks;
mod cli;
mod output;

use clap::Parser;
use std::io::Write;
use std::process::ExitCode;

fn main() -> ExitCode {
    // Clap convierte los argumentos del terminal en opciones tipadas.
    let cli = cli::Cli::parse();

    if cli.verbose {
        eprintln!("Running read-only checks against the default Linux paths.");
    }

    // El auditor central ejecuta cada área usando las rutas configuradas.
    let paths = audit::AuditPaths::default();
    let report = audit::run_audit(&paths);

    if cli.verbose {
        eprintln!("Completed {} checks.", report.checks.len());
    }

    // El formato se elige después de auditar, usando el mismo reporte.
    let rendered = if cli.json {
        match output::render_json(&report) {
            Ok(rendered) => rendered,
            Err(error) => {
                eprintln!("ERROR: could not render audit report: {error}");
                return ExitCode::from(2);
            }
        }
    } else {
        output::render_human(&report, cli.verbose)
    };

    let mut stdout = std::io::stdout().lock();
    if let Err(error) = stdout.write_all(rendered.as_bytes()) {
        eprintln!("ERROR: could not write audit report: {error}");
        return ExitCode::from(2);
    }

    ExitCode::from(warning_exit_code(report.summary.warn))
}

// INFO y ERROR parciales no cambian el código; solo WARN produce código 1.
fn warning_exit_code(warnings: usize) -> u8 {
    if warnings > 0 { 1 } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::warning_exit_code;

    #[test]
    fn no_warnings_returns_success_code() {
        assert_eq!(warning_exit_code(0), 0);
    }

    #[test]
    fn warnings_return_code_one() {
        assert_eq!(warning_exit_code(1), 1);
        assert_eq!(warning_exit_code(3), 1);
    }
}
