// File for Formatting output, printing results nicely, smaller helper functions, and converting data. 

pub fn log_scan_start(host: &str, start: u16, end: u16) {
    println!("{}", "=".repeat(44));
    println!("  TCP PORT SCANNER");
    println!("  Target : {}", host);
    println!("  Range  : {} - {}", start, end);
    println!("{}", "=".repeat(44));
}

pub fn log_check_port(results: Vec<crate::scanner::PortResult>, details: bool, elapsed: std::time::Duration) {
    let total = results.len();
    let open_count = results.iter().filter(|r| r.open).count();

    if details {
        println!("\n  --- All Ports ---");
        for r in &results {
            let status = if r.open { "[OPEN]  " } else { "[closed]" };
            println!("  {}  Port {:5}  {}", status, r.port, r.message);
        }
    }

    println!("\n  --- Open Ports ---");
    let open_ports: Vec<_> = results.iter().filter(|r| r.open).collect();
    if open_ports.is_empty() {
        println!("  No open ports found.");
    } else {
        for r in open_ports {
            println!("  [OPEN]  Port {}", r.port);
        }
    }

    log_scan_end(open_count, total, elapsed);
}

pub fn log_open_port(port: u16) {
    println!("[*] Port {} open", port);
}

pub fn log_scan_end(open: usize, total: usize, elapsed: std::time::Duration) {
    println!("\n{}", "=".repeat(44));
    println!("  SCAN COMPLETE");
    println!("  Scanned : {} ports", total);
    println!("  Open    : {}", open);
    println!("  Closed  : {}", total - open);
    println!("  Time    : {:.2}s", elapsed.as_secs_f64());
    println!("{}", "=".repeat(44));
}

pub fn log_resolve_error(host: &str) {
    eprintln!("Error: could not resolve host '{}'", host);
}

pub fn log_resolved_host(host: &str, ip: std::net::IpAddr) {
    println!("Resolved {} -> {}", host, ip);
}