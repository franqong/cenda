use clap::Parser;

// Clap genera el análisis de argumentos y las opciones comunes de la CLI.
#[derive(Debug, Parser)]
#[command(
    name = "cenda",
    version,
    about = "Read-only basic Linux security configuration auditor"
)]
pub struct Cli {
    /// Solicita salida JSON; su renderizado se agregará en MVP 0.8.
    #[arg(long)]
    pub json: bool,

    /// Muestra detalles del progreso de la auditoría.
    #[arg(long)]
    pub verbose: bool,
}

#[cfg(test)]
mod tests {
    use clap::{error::ErrorKind, Parser};

    use super::Cli;

    // Comprueba que Clap reconozca las opciones de Cenda.
    #[test]
    fn parses_json_and_verbose_options() {
        let cli = Cli::try_parse_from(["cenda", "--json", "--verbose"])
            .expect("known options should parse");

        assert!(cli.json);
        assert!(cli.verbose);
    }

    // Clap implementa la ayuda y la versión a partir de los atributos del struct.
    #[test]
    fn help_and_version_options_are_available() {
        let help = Cli::try_parse_from(["cenda", "--help"]).unwrap_err();
        let version = Cli::try_parse_from(["cenda", "--version"]).unwrap_err();

        assert_eq!(help.kind(), ErrorKind::DisplayHelp);
        assert_eq!(version.kind(), ErrorKind::DisplayVersion);
    }
}
