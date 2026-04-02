use std::fmt;
use std::io;
use serde::Deserialize;
use tokio::net::UdpSocket;
use tokio::time::{self, Duration};
use tracing_subscriber;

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
/// Telemetry data for a drone.
#[derive(Debug, Default)]
struct Telemetry {
    /// Current velocity in m/s (reserved for future use)
    #[allow(dead_code)]
    velocity: f64,
    /// Altitude in meters
    altitude: Option<f64>,
    /// Current flight mode (reserved for future use)
    #[allow(dead_code)]
    flight_mode: String,
    /// Battery percentage (0-100)
    battery: Option<f64>,
    /// GPS coordinates: (latitude, longitude, altitude)
    gps: Option<(f64, f64, f64)>,
    /// Orientation: (pitch, roll, yaw) in degrees
    orientation: Option<(f64, f64, f64)>,
    /// Temperature in Celsius
    temperature: Option<f64>,
    /// Signal strength (arbitrary units or dBm)
    signal_strength: Option<f64>,
    /// Timestamp of the telemetry reading (ISO 8601 string)
    timestamp: Option<String>,
}

enum SystemState {
    Nominal,
    Warning,
    Critical,
}

// Altitude thresholds in meters
const ALT_CRITICAL: f64 = 100.0;
const ALT_WARNING: f64 = 500.0;

// 3. Behavioral Logic
impl Telemetry {
    fn check_status(&self) -> SystemState {
        match self.altitude {
            Some(alt) if alt.is_nan() || alt < ALT_CRITICAL => SystemState::Critical,
            Some(alt) if alt < ALT_WARNING => SystemState::Warning,
            Some(_) => SystemState::Nominal,
            None => SystemState::Critical,
        }
    }
}

fn validate_telemetry(telemetry: &Telemetry) -> Result<(), String> {
    if let Some(battery) = telemetry.battery {
        if !(0.0..=100.0).contains(&battery) {
            return Err(format!("Battery value out of range: {}", battery));
        }
    }
    if let Some(temp) = telemetry.temperature {
        if !(-50.0..=100.0).contains(&temp) {
            return Err(format!("Temperature value out of plausible range: {}", temp));
        }
    }
    if let Some((lat, lon, alt)) = telemetry.gps {
        if !(-90.0..=90.0).contains(&lat) {
            return Err(format!("Latitude out of range: {}", lat));
        }
        if !(-180.0..=180.0).contains(&lon) {
            return Err(format!("Longitude out of range: {}", lon));
        }
        if !(-500.0..=10_000.0).contains(&alt) {
            return Err(format!("GPS altitude out of range: {}", alt));
        }
    }
    if let Some(alt) = telemetry.altitude {
        if alt.is_nan() || !(-500.0..=10_000.0).contains(&alt) {
            return Err(format!("Altitude out of range: {}", alt));
        }
    }
    if let Some((pitch, roll, yaw)) = telemetry.orientation {
        if !(-180.0..=180.0).contains(&pitch) || !(-180.0..=180.0).contains(&roll) {
            return Err(format!("Orientation pitch/roll out of range: {}/{}", pitch, roll));
        }
        if !(0.0..=360.0).contains(&yaw) {
            return Err(format!("Yaw out of range: {}", yaw));
        }
    }
    if let Some(sig) = telemetry.signal_strength {
        if !(-130.0..=0.0).contains(&sig) {
            return Err(format!("Signal strength out of range: {}", sig));
        }
    }
    Ok(())
}


/// Incoming telemetry from a UDP packet.
#[derive(Deserialize, Debug)]
struct IncomingTelemetry {
    altitude: Option<f64>,
    battery: Option<f64>,
    gps: Option<(f64, f64, f64)>,
    orientation: Option<(f64, f64, f64)>,
    temperature: Option<f64>,
    signal_strength: Option<f64>,
    timestamp: Option<String>,
}

fn parse_telemetry_json(data: &str) -> Result<IncomingTelemetry, String> {
    serde_json::from_str::<IncomingTelemetry>(data).map_err(|e| format!("Failed to parse JSON: {}", e))
}

#[tokio::main]
async fn main() -> io::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter("drone_monitor=debug,info")
        .init();

    let socket = UdpSocket::bind("127.0.0.1:8080").await?;
    tracing::info!("Telemetry Node Online. Listening on 127.0.0.1:8080");

    let mut telemetry = Telemetry {
        velocity: 0.0,
        altitude: Some(500.0),
        flight_mode: String::from("NAV"),
        battery: None,
        gps: None,
        orientation: None,
        temperature: None,
        signal_strength: None,
        timestamp: None,
    };

    // Max IPv4 UDP payload; reject packets that fill the buffer (indicates truncation)
    let mut buf = vec![0u8; 65_507];

    let shutdown = tokio::signal::ctrl_c();
    tokio::pin!(shutdown);

    loop {
        tokio::select! {
            // BRANCH 1: Network Ingestion
            result = socket.recv_from(&mut buf) => {
                let (size, addr) = match result {
                    Ok(v) => v,
                    Err(e) => {
                        tracing::error!(error = %e, "recv_from failed, continuing");
                        continue;
                    }
                };

                if size >= buf.len() {
                    tracing::warn!(%addr, "Packet exceeds buffer size, dropping");
                    continue;
                }

                let trimmed_data = match std::str::from_utf8(&buf[..size]) {
                    Ok(s) => s.trim(),
                    Err(_) => {
                        tracing::warn!(%addr, "Non-UTF-8 packet dropped");
                        continue;
                    }
                };

                match parse_telemetry_json(trimmed_data) {
                    Ok(incoming) => {
                        telemetry.altitude = incoming.altitude;
                        telemetry.battery = incoming.battery;
                        telemetry.gps = incoming.gps;
                        telemetry.orientation = incoming.orientation;
                        telemetry.temperature = incoming.temperature;
                        telemetry.signal_strength = incoming.signal_strength;
                        telemetry.timestamp = incoming.timestamp.clone();
                        match validate_telemetry(&telemetry) {
                            Ok(()) => {
                                let status = telemetry.check_status();
                                tracing::info!(
                                    %addr,
                                    altitude = ?telemetry.altitude,
                                    status = %status,
                                    battery = ?telemetry.battery,
                                    temperature = ?telemetry.temperature,
                                    signal_strength = ?telemetry.signal_strength,
                                    "Telemetry accepted"
                                );
                            },
                            Err(e) => {
                                tracing::warn!(%addr, reason = %e, "Telemetry validation rejected");
                            }
                        }
                    },
                    Err(e) => {
                        // Sanitize payload before logging to prevent log injection
                        let safe_preview: String = trimmed_data.chars()
                            .take(200)
                            .flat_map(|c| c.escape_default())
                            .collect();
                        tracing::warn!(%addr, payload = %safe_preview, error = %e, "Malformed packet rejected");
                    }
                }
            }

            // BRANCH 2: Watchdog Timer
            _ = time::sleep(Duration::from_secs(5)) => {
                tracing::error!("SIGNAL LOST - no packet received for 5 seconds");
                telemetry.altitude = None;
                tracing::warn!(status = %telemetry.check_status(), "Attempting to re-establish connection");
            }

            // BRANCH 3: Graceful Shutdown
            _ = &mut shutdown => {
                tracing::info!("Shutdown signal received, exiting");
                break;
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base_telemetry() -> Telemetry {
        Telemetry {
            velocity: 0.0,
            altitude: Some(500.0),
            flight_mode: String::from("NAV"),
            battery: Some(80.0),
            gps: Some((40.0, -74.0, 100.0)),
            orientation: Some((0.0, 0.0, 90.0)),
            temperature: Some(22.0),
            signal_strength: Some(-65.0),
            timestamp: None,
        }
    }

    #[test]
    fn validate_valid_telemetry_passes() {
        assert!(validate_telemetry(&base_telemetry()).is_ok());
    }

    #[test]
    fn validate_battery_out_of_range() {
        let mut t = base_telemetry();
        t.battery = Some(150.0);
        assert!(validate_telemetry(&t).is_err());
    }

    #[test]
    fn validate_temperature_out_of_range() {
        let mut t = base_telemetry();
        t.temperature = Some(200.0);
        assert!(validate_telemetry(&t).is_err());
    }

    #[test]
    fn validate_gps_lat_out_of_range() {
        let mut t = base_telemetry();
        t.gps = Some((100.0, 0.0, 0.0));
        assert!(validate_telemetry(&t).is_err());
    }

    #[test]
    fn validate_altitude_nan_fails() {
        let mut t = base_telemetry();
        t.altitude = Some(f64::NAN);
        assert!(validate_telemetry(&t).is_err());
    }

    #[test]
    fn validate_orientation_yaw_out_of_range() {
        let mut t = base_telemetry();
        t.orientation = Some((0.0, 0.0, 400.0));
        assert!(validate_telemetry(&t).is_err());
    }

    #[test]
    fn check_status_nan_altitude_is_critical() {
        let mut t = base_telemetry();
        t.altitude = Some(f64::NAN);
        assert!(matches!(t.check_status(), SystemState::Critical));
    }

    #[test]
    fn check_status_none_altitude_is_critical() {
        let mut t = base_telemetry();
        t.altitude = None;
        assert!(matches!(t.check_status(), SystemState::Critical));
    }

    #[test]
    fn parse_valid_json() {
        let json = r#"{"altitude":350.0,"battery":80.0}"#;
        assert!(parse_telemetry_json(json).is_ok());
    }

    #[test]
    fn parse_invalid_json_returns_err() {
        assert!(parse_telemetry_json("not json").is_err());
    }
}