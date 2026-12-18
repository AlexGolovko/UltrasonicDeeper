from machine import UART

# Initialize UART
uart = UART(1, baudrate=9600, tx=21, rx=20)  # Using GPIO21 as TX and GPIO20 as RX
# uart = UART(1, baudrate=115200, tx=21, rx=20)  # Using GPIO21 as TX and GPIO20 as RX

def parse_gpgga(sentence):
    parts = sentence.split(',')

    if len(parts) < 15 or parts[0] != '$GPGGA':
        return None  # Not a valid GPGGA sentence

    time_utc = parts[1]
    latitude = parts[2]
    lat_direction = parts[3]
    longitude = parts[4]
    lon_direction = parts[5]
    fix_quality = parts[6]
    num_satellites = parts[7]
    altitude = parts[9]
    altitude_units = parts[10]

    # Return a dictionary with the parsed data
    return {
        'time_utc': time_utc,
        'latitude': latitude,
        'lat_direction': lat_direction,
        'longitude': longitude,
        'lon_direction': lon_direction,
        'fix_quality': fix_quality,
        'num_satellites': num_satellites,
        'altitude': altitude,
        'altitude_units': altitude_units,
    }

while True:
    if uart.any():
        nmea_sentence = uart.readline().decode('utf-8').strip()

        # Only process GPGGA sentences
        if nmea_sentence.startswith('$GPGGA'):
            print('Dirty message'+str(nmea_sentence))
            gps_data = parse_gpgga(nmea_sentence)

            # Print the parsed data (you can also process it further as needed)
            if gps_data:
                for key, value in gps_data.items():
                    print(f"{key}: {value}")
                print("-------")
