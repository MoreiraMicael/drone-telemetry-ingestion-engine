import socket
import time
import json
import math

def send_packet(sock, addr, payload, description):
    if isinstance(payload, dict):
        data = json.dumps(payload).encode('utf-8')
    elif isinstance(payload, str):
        data = payload.encode('utf-8')
    else:
        data = payload
    print(f"Sending: {description}")
    sock.sendto(data, addr)
    time.sleep(0.5)


def main():
    addr = ("127.0.0.1", 8080)
    sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)

    # 1. Valid telemetry packet
    valid_packet = {
        "drone_id": "DRONE123",
        "battery": 85,
        "latitude": 37.7749,
        "longitude": -122.4194,
        "altitude": 120.5
    }
    send_packet(sock, addr, valid_packet, "Valid telemetry packet")

    # 2. Invalid: battery out of range
    invalid_battery = valid_packet.copy()
    invalid_battery["battery"] = 150
    send_packet(sock, addr, invalid_battery, "Invalid: battery out of range (150)")

    # 3. Invalid: malformed JSON
    malformed_json = '{"drone_id": "DRONE123", "battery": 90, "latitude": 37.77, "longitude": -122.41, "altitude": 120.5'  # missing closing }
    send_packet(sock, addr, malformed_json, "Invalid: malformed JSON")

    # 4. Edge-case: NaN altitude
    nan_altitude = valid_packet.copy()
    nan_altitude["altitude"] = float('nan')
    # Use custom encoder to allow NaN
    data = json.dumps(nan_altitude, allow_nan=True).encode('utf-8')
    print("Sending: Edge-case: NaN altitude")
    sock.sendto(data, addr)
    time.sleep(0.5)

    # 5. Edge-case: missing fields (no altitude)
    missing_altitude = valid_packet.copy()
    del missing_altitude["altitude"]
    send_packet(sock, addr, missing_altitude, "Edge-case: missing altitude field")

    # 6. Invalid: latitude out of range
    invalid_lat = valid_packet.copy()
    invalid_lat["latitude"] = 100.0
    send_packet(sock, addr, invalid_lat, "Invalid: latitude out of range (100.0)")

    # 7. Invalid: non-UTF-8 binary
    binary_payload = b'\xff\xfe\xfd\xfc\xfb\xfa'
    send_packet(sock, addr, binary_payload, "Invalid: non-UTF-8 binary payload")

    print("All packets sent. Check drone_monitor logs for responses.")

if __name__ == "__main__":
    main()
