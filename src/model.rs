use serde::Serialize;

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Pass,
    Warn,
    Info,
    Error,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    Ssh,
    Users,
    Permissions,
}

#[derive(Serialize)]
pub struct CheckResult {
    pub id: String,
    pub category: Category,
    pub status: Status,
    pub message: String,
    pub recommendation: Option<String>,
}

// Cuenta cuántos checks terminaron en cada estado.
#[derive(Default, Serialize)]
pub struct Summary {
    pub pass: usize,
    pub warn: usize,
    pub info: usize,
    pub error: usize,
}

impl Summary {
    // Calcula los contadores a partir de los resultados, sin volver a ejecutar checks.
    fn from_checks(checks: &[CheckResult]) -> Self {
        let mut summary = Self::default();

        for check in checks {
            match check.status {
                Status::Pass => summary.pass += 1,
                Status::Warn => summary.warn += 1,
                Status::Info => summary.info += 1,
                Status::Error => summary.error += 1,
            }
        }

        summary
    }
}

// Incluye metadata estable junto con todos los hallazgos y su resumen.
#[derive(Serialize)]
pub struct AuditReport {
    pub tool: &'static str,
    pub version: &'static str,
    pub schema_version: u32,
    pub checks: Vec<CheckResult>,
    pub summary: Summary,
}

impl AuditReport {
    // Construye el reporte y calcula el resumen una sola vez.
    pub fn new(checks: Vec<CheckResult>) -> Self {
        let summary = Summary::from_checks(&checks);

        Self {
            tool: "cenda",
            version: env!("CARGO_PKG_VERSION"),
            schema_version: 1,
            checks,
            summary,
        }
    }
}

pub struct PasswdEntry {
    pub username: String,
    pub uid: u32,
    // Se conservan en el modelo aunque las reglas actuales aún no los consumen.
    #[allow(dead_code)]
    pub gid: u32,
    #[allow(dead_code)]
    pub home: String,
    pub shell: String
}

pub enum ParseError {
    InvalidFieldCount,
    EmptyUsername,
    InvalidUid,
    InvalidGid,
}

#[cfg(test)]
mod tests {
    use super::{AuditReport, Category, CheckResult, Status};

    // Crea un resultado pequeño para ejercitar los cuatro contadores.
    fn check(status: Status) -> CheckResult {
        CheckResult {
            id: String::from("test_check"),
            category: Category::Users,
            status,
            message: String::from("test"),
            recommendation: None,
        }
    }

    #[test]
    fn report_counts_each_status_and_keeps_checks() {
        let report = AuditReport::new(vec![
            check(Status::Pass),
            check(Status::Pass),
            check(Status::Warn),
            check(Status::Info),
            check(Status::Error),
        ]);

        assert_eq!(report.checks.len(), 5);
        assert_eq!(report.summary.pass, 2);
        assert_eq!(report.summary.warn, 1);
        assert_eq!(report.summary.info, 1);
        assert_eq!(report.summary.error, 1);
    }
}
