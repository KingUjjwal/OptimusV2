#[derive(clap::Parser, Debug, Clone)]
#[command(name = "optimus-server", about = "Document data extraction API server")]
pub struct Config {
    #[arg(long, env = "OPTIMUS_HOST", default_value = "127.0.0.1")]
    pub host: String,

    #[arg(long, env = "OPTIMUS_PORT", default_value = "3000")]
    pub port: u16,

    #[arg(long, env = "OPTIMUS_MAX_FILE_SIZE", default_value = "52428800")]
    pub max_file_size: usize,
}
