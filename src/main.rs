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

    ExitCode::from(audit_exit_code(&report))
}

// INFO y ERROR parciales no cambian el código; solo WARN produce código 1.
fn audit_exit_code(report: &model::AuditReport) -> u8 {
    if report.summary.warn > 0 { 1 } else { 0 }
}

#[cfg(test)]
mod tests {
    use super::audit_exit_code;
    use crate::model::{AuditReport, Category, CheckResult, Status};

    // Construye hallazgos mínimos para probar el código del reporte.
    fn report(statuses: &[Status]) -> AuditReport {
        AuditReport::new(
            statuses
                .iter()
                .map(|status| CheckResult {
                    id: String::from("test_check"),
                    category: Category::Users,
                    status: *status,
                    message: String::from("test"),
                    recommendation: None,
                })
                .collect(),
        )
    }

    #[test]
    fn info_and_partial_errors_return_success_code() {
        let report = report(&[Status::Info, Status::Error]);

        assert_eq!(audit_exit_code(&report), 0);
    }

    #[test]
    fn warnings_return_code_one() {
        let report = report(&[Status::Pass, Status::Warn, Status::Info]);

        assert_eq!(audit_exit_code(&report), 1);
    }
}
