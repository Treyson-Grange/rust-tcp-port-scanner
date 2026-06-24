// Just define structure and expectations of our cli args
use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "tcp_port_scanner",
    about = "Asynchronous TCP port scanner",
    long_about = None
)]
pub struct Args {
    /// Target hostname or IP address
    #[arg(default_value = "127.0.0.1")]
    pub host: String,

    /// First port in the scan range
    #[arg(default_value_t = 1)]
    pub start_port: u16,

    /// Last port in the scan range
    #[arg(default_value_t = 65535)]
    pub end_port: u16,

    /// Print every port result, not just open ones
    #[arg(long)]
    pub details: bool,
}
