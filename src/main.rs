mod audit;
mod model;
mod checks;
mod cli;
mod output;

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

    // La salida presenta el reporte existente y no vuelve a ejecutar reglas.
    print!("{}", output::render_human(&report, cli.verbose));
}
