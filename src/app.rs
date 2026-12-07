use crate::parser::{Args, Command};
use clap::Parser;
use ricense::licenses::{LICENSES, collect_license_text, create_license};

pub struct App;
impl App {
    pub fn run() -> anyhow::Result<()> {
        let args = Args::parse();
        match args.command {
            Command::List => {
                LICENSES.iter().for_each(|l| println!("{}", l));
            }
            Command::Create {
                license_type,
                license_file,
            } => {
                let license_text = collect_license_text(&license_type)?;
                create_license(&license_file, license_text)?;
            }
        }
        Ok(())
    }
}
