use clap::{Parser, Subcommand};
use sigmaos_element::{ElementConfig, MatrixRoom};
use std::process;

#[derive(Parser)]
#[command(name = "sigmaos-element", about = "Element/Matrix client config manager")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Print Matrix API URL for a homeserver
    ApiUrl {
        #[arg(default_value = "https://matrix.sigmaos.org")]
        server: String,
    },
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::ApiUrl { server } => {
            let mut cfg = ElementConfig::new(server, "sigmaos").unwrap_or_else(|e| {
                eprintln!("Error: {}", e);
                process::exit(1);
            });
            let _ = cfg.add_room(MatrixRoom {
                id: "!general:sigmaos.org".to_string(),
                alias: Some("#general:sigmaos.org".to_string()),
                encrypted: true,
            });
            println!("{}", cfg.matrix_api_url());
        }
    }
}
