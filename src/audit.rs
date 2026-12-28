use std::path::PathBuf;

use crate::checks::{passwd, permissions, ssh};
use crate::model::AuditReport;

// Mantiene juntas las rutas del sistema y permite reemplazarlas en tests.
pub struct AuditPaths {
    pub passwd: PathBuf,
    pub group: PathBuf,
    pub shadow: PathBuf,
    pub sshd_config: PathBuf,
}

// Define las rutas Linux que se inspeccionan en una ejecución normal.
impl Default for AuditPaths {
    fn default() -> Self {
        Self {
            passwd: PathBuf::from("/etc/passwd"),
            group: PathBuf::from("/etc/group"),
            shadow: PathBuf::from("/etc/shadow"),
            sshd_config: PathBuf::from("/etc/ssh/sshd_config"),
        }
    }
}

// Ejecuta todos los checks y reúne incluso los que reportan errores parciales.
pub fn run_audit(paths: &AuditPaths) -> AuditReport {
    let mut checks = Vec::new();

    checks.extend(passwd::audit_passwd_file(&paths.passwd));
    checks.extend(ssh::audit_sshd_config(&paths.sshd_config));
    checks.extend(permissions::audit_critical_files(
        &paths.passwd,
        &paths.group,
        &paths.shadow,
    ));

    AuditReport::new(checks)
}

#[cfg(test)]
mod tests {
    use super::{AuditPaths, run_audit};

    // Archivos ausentes generan resultados y no impiden ejecutar los demás checks.
    #[test]
    fn missing_paths_produce_a_partial_report_instead_of_panicking() {
        let missing_directory = std::env::temp_dir().join(format!(
            "cenda-audit-test-missing-{}",
            std::process::id()
        ));
        let paths = AuditPaths {
            passwd: missing_directory.join("passwd"),
            group: missing_directory.join("group"),
            shadow: missing_directory.join("shadow"),
            sshd_config: missing_directory.join("sshd_config"),
        };

        let report = run_audit(&paths);

        assert_eq!(report.checks.len(), 6);
        assert_eq!(report.summary.error, 4);
        assert_eq!(report.summary.info, 2);
    }
}
