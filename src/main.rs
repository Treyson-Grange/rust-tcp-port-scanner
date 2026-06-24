// Take input → pass it to logic → print results
mod args;
mod scanner;
mod utils;

use args::Args;
use clap::Parser;

#[tokio::main]
async fn main() {
    let args = Args::parse();

    scanner::scan_ports(&args.host, args.start_port, args.end_port, args.details).await;
}
