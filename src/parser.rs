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
        #[arg(help = "The type of preferred license, for example MIT.")]
        license_type: String,

        #[arg(default_value = "LICENSE", help = "Path you want license to be saved.")]
        license_file: String,
    },
}
