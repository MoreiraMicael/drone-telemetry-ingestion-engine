use std::fmt;
use tokio::net::UdpSocket;
use std::io;

// 1. Presentation Logic (Traits)
impl fmt::Display for SystemState {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            SystemState::Nominal => write!(f, "Nominal"),
            SystemState::Warning => write!(f, "Warning"),
            SystemState::Critical => write!(f, "Critical"),
        }
    }
}

// 2. Data Structures
struct Telemetry {
    #[allow(dead_code)]
    velocity: f64,
    altitude: Option<f64>,
    #[allow(dead_code)]
    flight_mode: String,
}

enum SystemState {
    Nominal,
    Warning,
    Critical,
}

// 3. Behavioral Logic
impl Telemetry {
    fn check_status(&self) -> SystemState {
        if let Some(altitude) = self.altitude {
            if altitude < 100.0 {
                SystemState::Critical
            } else if altitude < 500.0 {
                SystemState::Warning
            } else {
                SystemState::Nominal
            }
        } else {
            SystemState::Critical
        }
    }

    fn update_altitude(&mut self, new_altitude: f64) {
        self.altitude = Some(new_altitude);
    }
}

fn parse_radio_data(data: &str) -> Result<f64, String> {
    match data.parse::<f64>() {
        Ok(number) => Ok(number),
        Err(_) => Err(String::from("Failed to parse")),
    }
}

use tokio::time::{self, Duration}; // Add this to your imports

#[tokio::main]
async fn main() -> io::Result<()> {
    let socket = UdpSocket::bind("127.0.0.1:8080").await?;
    println!("Telemetry Node Online. Listening on 127.0.0.1:8080");

    let mut telemetry = Telemetry {
        velocity: 0.0,
        altitude: Some(500.0),
        flight_mode: String::from("NAV"),
    };

    let mut buf = [0; 1024];

    loop {
        // tokio::select! races these two branches
        tokio::select! {
            // BRANCH 1: Network Ingestion
            result = socket.recv_from(&mut buf) => {
                let (size, addr) = result?;
                let raw_data = String::from_utf8_lossy(&buf[..size]);
                let trimmed_data = raw_data.trim();

                match parse_radio_data(trimmed_data) {
                    Ok(new_alt) => {
                        telemetry.update_altitude(new_alt);
                        let status = telemetry.check_status();
                        println!("[OK] From {}: Alt {}m | Status: {}", addr, new_alt, status);
                    },
                    Err(_) => {
                        println!("[REJECTED] Malformed packet from {}: '{}'", addr, trimmed_data);
                    }
                }
            }

            // BRANCH 2: The Watchdog Timer
            _ = time::sleep(Duration::from_secs(5)) => {
                // If we reach here, no UDP packet arrived for 5 seconds.
                println!("\n[!!!] CRITICAL ALERT: SIGNAL LOST");
                
                // Erase the last known altitude to force a Critical state
                telemetry.altitude = None; 
                
                println!("[SYSTEM] Current State: {}", telemetry.check_status());
                println!("[SYSTEM] Attempting to re-establish connection...\n");
                
                // We don't break the loop; we keep waiting for the signal to return.
            }
        }
    }
}