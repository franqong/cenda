mod audit;
mod model;
mod checks;
mod cli;
mod output;

use clap::Parser;

fn main() -> Result<(), serde_json::Error> {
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

    // El formato se elige después de auditar; un error de serialización se propaga.
    let rendered = if cli.json {
        output::render_json(&report)?
    } else {
        output::render_human(&report, cli.verbose)
    };

    print!("{rendered}");
    Ok(())
}
