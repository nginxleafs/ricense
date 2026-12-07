use clap::{Parser, Subcommand};

#[derive(Parser)]
pub struct Args {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    List,
    Create {
        #[arg(help = "The preferred license type, e.g. MIT")]
        license_type: String,

        #[arg(
            default_value = "LICENSE",
            help = "Path where the license will be saved"
        )]
        license_file: String,
    },
}
