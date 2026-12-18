from machine import UART, Pin
import time

# Initialize UART (adjust TX and RX pins as per your setup)
uart = UART(1, baudrate=115200, parity=None, stop=2, tx=21, rx=20)
# PGA460 constants
SYNC_BYTE = 0x55  # Sync byte for PGA460 UART communication
UART_ADDR = 0x00  # Default UART address (controller is talking to device address 0x0)
READ_REGISTER_CMD = 0x09  # Command to read a register

# Register to read
REGISTER_ADDR = 0x1B  # Example register to read from the PGA460

# Function to calculate checksum
def calculate_checksum(data_bytes):
    checksum = 0
    for byte in data_bytes:
        checksum ^= byte
    return checksum

# Function to read from a register
def read_register(register):
    # Prepare the command to read the specified register
    data_bytes = [UART_ADDR, READ_REGISTER_CMD, register]
    data_bytes = [ READ_REGISTER_CMD, register]
    checksum = calculate_checksum(data_bytes)
    command = bytes([SYNC_BYTE] + data_bytes + [checksum])
    print("Command to send:", [hex(b) for b in command])
    # Send the command to PGA460
    uart.write(command)
    time.sleep(0.1)  # Allow time for PGA460 to respond

    # Read the response from PGA460 (diag, data, checksum)
    expected_response_length = 3  # diag byte + data byte + checksum byte
    response = uart.read(expected_response_length)
    print(response)
    if response and len(response) == expected_response_length:
        # Extract and verify the response
        diag = response[0]
        data = response[1]
        received_checksum = response[2]

        # Validate checksum
        checksum_data = [diag, data]
        calculated_checksum = calculate_checksum(checksum_data)
        if calculated_checksum != received_checksum:
            print("Checksum mismatch.")
            return

        # Print the register data
        print(f"Diagnostic: 0x{diag:02X}, Data: 0x{data:02X}")
    else:
        print("Failed to read register data.")

# Call the function to read register 0x1B
#read_register(REGISTER_ADDR)
command = bytes([0x55, 0x09, 0x1B, 0xDB])
print("Command to send:", [hex(b) for b in command])
uart.write(bytes([0x55, 0x10,]))
time.sleep(1)
print(uart.read())