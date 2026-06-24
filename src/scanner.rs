// The engine
// trying our TCP connections.
// Deciding if it's open or closed.
// General loop
// Concurrentcy
// Timeouts.

use crate::utils;
use std::net::IpAddr;
use tokio::net::{lookup_host, TcpStream};
use tokio::time::{timeout, Duration};

pub async fn scan_ports(host: &str, start_port: u16, end_port: u16, details: bool) {
    utils::log_scan_start(host, start_port, end_port);

    // Resolve hostname once before spawning tasks.
    // Fails fast with a clear error instead of a generic connection error per port.
    let resolved_ip: IpAddr = match lookup_host(format!("{}:0", host)).await {
        Ok(mut addrs) => match addrs.next() {
            Some(addr) => addr.ip(),
            None => {
                utils::log_resolve_error(host);
                return;
            }
        },
        Err(_) => {
            utils::log_resolve_error(host);
            return;
        }
    };

    utils::log_resolved_host(host, resolved_ip);

    let mut tasks = vec![];

    for port in start_port..=end_port {
        // IpAddr is Copy, so no clone needed
        let task = tokio::spawn(async move {
            is_open(resolved_ip, port).await
        });

        tasks.push(task);
    }
    let mut results = vec![];

    for task in tasks { 
        if let Ok(result) = task.await {
            results.push(result);
        }
    }
    utils::log_check_port(results, details);
}

async fn is_open(ip: IpAddr, port: u16) -> PortResult {
    let addr = format!("{}:{}", ip, port);

    let result =
        timeout(Duration::from_millis(300), TcpStream::connect(&addr)).await;

    match result {
        Ok(Ok(_)) => {
            utils::log_open_port(port);

            PortResult {
                port,
                open: true,
                message: "open".to_string(),
            }
        },
        Ok(Err(e)) => PortResult {
            port,
            open: false,
            message: format!("connection error: {:?}", e),
        },
        Err(_) => PortResult {
            port,
            open: false,
            message: "timeout".to_string(),
        },
    }
}


pub struct PortResult {
    pub port: u16,
    pub open: bool,
    pub message: String,
}