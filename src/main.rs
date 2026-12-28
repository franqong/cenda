mod audit;
mod model;
mod checks;
mod cli;

use clap::Parser;

fn main() {
    // Clap convierte los argumentos del terminal en opciones tipadas.
    let cli = cli::Cli::parse();

    if cli.verbose {
        eprintln!("Running read-only checks against the default Linux paths.");
    }
    if cli.json {
        eprintln!("JSON output is not implemented yet; rendering human-readable output.");
    }

    // El auditor central ejecuta cada área usando las rutas configuradas.
    let paths = audit::AuditPaths::default();
    let report = audit::run_audit(&paths);

    if cli.verbose {
        eprintln!("Completed {} checks.", report.checks.len());
    }

    println!("Linux Security Audit\n====================");
    print_category(&report, model::Category::Users, "USERS");
    print_category(&report, model::Category::Permissions, "PERMISSIONS");
    print_category(&report, model::Category::Ssh, "SSH");

    println!("\nSummary");
    println!("  PASS: {}", report.summary.pass);
    println!("  WARN: {}", report.summary.warn);
    println!("  INFO: {}", report.summary.info);
    println!("  ERROR: {}", report.summary.error);
}

// Muestra resultados de una categoría sin volver a evaluar sus reglas.
fn print_category(report: &model::AuditReport, category: model::Category, title: &str) {
    println!("\n[{title}]");

    for check in report
        .checks
        .iter()
        .filter(|check| check.category == category)
    {
        let status = match check.status {
            model::Status::Pass => "PASS",
            model::Status::Warn => "WARN",
            model::Status::Info => "INFO",
            model::Status::Error => "ERROR",
        };

        println!("  {status:<5} {}", check.message);

        if let Some(recommendation) = &check.recommendation {
            println!("      Recommendation: {recommendation}");
        }
    }
}
