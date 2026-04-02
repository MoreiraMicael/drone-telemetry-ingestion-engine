# Drone Monitor Development Plan

This plan details the steps and sub-tasks for each major feature area. Use this as a living document to track progress and clarify requirements as development proceeds.

## Telemetry Expansion
- [x] Identify additional telemetry fields (battery, GPS, orientation, temperature, etc.)
- [x] Update `Telemetry` struct to include new fields
- [x] Update UDP packet parsing to extract new fields
- [x] Validate and sanitize incoming telemetry data
- [x] Document expected telemetry format

## Logging & Persistence
- [ ] Research suitable logging crates (e.g., `log`, `env_logger`)
- [ ] Implement logging for telemetry events and errors
- [ ] Design schema for telemetry history storage
- [ ] Integrate a lightweight database (e.g., SQLite, sled) for persistence
- [ ] Add periodic or event-driven data flush to storage
- [ ] Provide log rotation or archival strategy

## Monitoring & Visualization
- [ ] Define requirements for web dashboard (metrics, charts, alerts)
- [ ] Select a web framework (e.g., `warp`, `axum`)
- [ ] Implement REST API endpoints for telemetry data
- [ ] Build frontend dashboard (can use JS framework or static HTML)
- [ ] Integrate real-time updates (WebSocket or polling)
- [ ] Add authentication/authorization if needed

## Error Handling & Validation
- [ ] Audit all parsing and network code for error cases
- [ ] Improve error messages and logging for malformed packets
- [ ] Add unit tests for error scenarios
- [ ] Implement retry or fallback logic where appropriate
- [ ] Document error handling strategy

## Multi-Drone Support
- [ ] Design data structures to track multiple drones (by source IP, ID, etc.)
- [ ] Update packet handling to associate data with correct drone
- [ ] Display per-drone status in logs and dashboard
- [ ] Add configuration for known drones (optional)
- [ ] Test with simulated multiple drone sources

## Configuration
- [ ] Choose configuration method (file, env vars, CLI args)
- [ ] Implement configuration loading at startup
- [ ] Document all configurable parameters
- [ ] Add validation for configuration values

## Testing
- [ ] Write unit tests for telemetry parsing and status logic
- [ ] Add integration tests for UDP/network handling
- [ ] Set up CI for automated test runs
- [ ] Add test cases for error and edge scenarios
- [ ] Document test coverage and gaps

---
Update this plan as features are added, changed, or completed. Use checkboxes to track progress.
