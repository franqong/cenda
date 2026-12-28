use std::path::Path;

mod model;
mod checks;

fn main() {
    let mut all_checks = Vec::new();

    // Cada módulo devuelve hallazgos y main los reúne sin reimplementar reglas.
    all_checks.extend(checks::passwd::audit_passwd_file(Path::new("/etc/passwd")));
    all_checks.extend(checks::permissions::audit_critical_files(
        Path::new("/etc/passwd"),
        Path::new("/etc/group"),
        Path::new("/etc/shadow"),
    ));
    all_checks.extend(checks::ssh::audit_sshd_config(Path::new(
        "/etc/ssh/sshd_config",
    )));

    // El reporte conserva todos los hallazgos y calcula su resumen por estado.
    let report = model::AuditReport::new(all_checks);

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
