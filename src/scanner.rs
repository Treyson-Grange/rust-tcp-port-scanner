// The engine
// trying our TCP connections.
// Deciding if it's open or closed.
// General loop
// Concurrentcy
// Timeouts.

use crate::utils;
use std::net::IpAddr;
use std::sync::Arc;
use tokio::net::{lookup_host, TcpStream};
use tokio::sync::Semaphore;
use tokio::time::{timeout, Duration};

// Max number of concurrent TCP connection attempts.
// Prevents exhausting OS file descriptors on large scans.
const MAX_CONCURRENT: usize = 500;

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

    let semaphore = Arc::new(Semaphore::new(MAX_CONCURRENT));
    let scan_start = std::time::Instant::now();
    let mut tasks = vec![];

    for port in start_port..=end_port {
        // Acquire a permit before spawning — blocks here if MAX_CONCURRENT tasks are active.
        let permit = semaphore.clone().acquire_owned().await.unwrap();

        let task = tokio::spawn(async move {
            let result = is_open(resolved_ip, port).await;
            // Permit is dropped here, releasing the slot for the next task.
            drop(permit);
            result
        });

        tasks.push(task);
    }

    let mut results = vec![];

    for task in tasks { 
        if let Ok(result) = task.await {
            results.push(result);
        }
    }

    let elapsed = scan_start.elapsed();
    utils::log_check_port(results, details, elapsed);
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