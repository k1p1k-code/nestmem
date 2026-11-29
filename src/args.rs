use std::path::PathBuf;
use clap::Parser;

#[derive(Parser, Debug)]
#[command(name = "nestmem", version)]
pub struct Args {
    #[arg(short = 'c', long = "config-path", default_value = "config-nestmem.yaml")]
    pub config_path: PathBuf,
}
