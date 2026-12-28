use std::fmt::Write as _;

use crate::model::{AuditReport, Category, CheckResult, Status, Summary};

// Convierte el reporte ya calculado a texto, sin ejecutar checks.
pub fn render_human(report: &AuditReport, verbose: bool) -> String {
    let mut output = String::from("Linux Security Audit\n====================\n");

    for (category, title) in [
        (Category::Users, "USERS"),
        (Category::Permissions, "PERMISSIONS"),
        (Category::Ssh, "SSH"),
    ] {
        writeln!(output, "\n[{title}]").expect("writing to a String cannot fail");

        for check in report
            .checks
            .iter()
            .filter(|check| check.category == category)
        {
            append_check(&mut output, check, verbose);
        }
    }

    append_summary(&mut output, &report.summary);
    output
}

// Formatea un resultado y agrega su recomendación si tiene una.
fn append_check(output: &mut String, check: &CheckResult, verbose: bool) {
    let status = match check.status {
        Status::Pass => "PASS",
        Status::Warn => "WARN",
        Status::Info => "INFO",
        Status::Error => "ERROR",
    };

    if verbose {
        writeln!(output, "  {status:<5} {} ({})", check.message, check.id)
            .expect("writing to a String cannot fail");
    } else {
        writeln!(output, "  {status:<5} {}", check.message)
            .expect("writing to a String cannot fail");
    }

    if let Some(recommendation) = &check.recommendation {
        writeln!(output, "      Recommendation: {recommendation}")
            .expect("writing to a String cannot fail");
    }
}

// Añade al final los contadores que ya calculó AuditReport.
fn append_summary(output: &mut String, summary: &Summary) {
    output.push_str("\nSummary\n-------\n");
    writeln!(output, "PASS: {}", summary.pass).expect("writing to a String cannot fail");
    writeln!(output, "WARN: {}", summary.warn).expect("writing to a String cannot fail");
    writeln!(output, "INFO: {}", summary.info).expect("writing to a String cannot fail");
    writeln!(output, "ERROR: {}", summary.error).expect("writing to a String cannot fail");
}

#[cfg(test)]
mod tests {
    use super::render_human;
    use crate::model::{AuditReport, Category, CheckResult, Status};

    // La salida normal muestra estado, mensaje, recomendación y resumen.
    #[test]
    fn human_output_shows_recommendations_and_summary() {
        let report = AuditReport::new(vec![CheckResult {
            id: String::from("ssh_password_authentication"),
            category: Category::Ssh,
            status: Status::Warn,
            message: String::from("SSH password authentication is enabled"),
            recommendation: Some(String::from("Review the setting")),
        }]);

        let rendered = render_human(&report, false);

        assert!(rendered.contains("[SSH]"));
        assert!(rendered.contains("WARN  SSH password authentication is enabled"));
        assert!(rendered.contains("Recommendation: Review the setting"));
        assert!(rendered.contains("WARN: 1"));
        assert!(!rendered.contains("ssh_password_authentication"));
    }

    // El modo verbose agrega el identificador sin cambiar el hallazgo.
    #[test]
    fn verbose_output_includes_check_identifiers() {
        let report = AuditReport::new(vec![CheckResult {
            id: String::from("passwd_malformed_entries"),
            category: Category::Users,
            status: Status::Pass,
            message: String::from("No malformed entries detected"),
            recommendation: None,
        }]);

        let rendered = render_human(&report, true);

        assert!(rendered.contains("No malformed entries detected (passwd_malformed_entries)"));
    }
}
