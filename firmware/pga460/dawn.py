from machine import UART, Pin
import time

# Initialize UART (adjust TX and RX pins as per your setup)
uart = UART(1, baudrate=115200, parity=None, stop=2, tx=21, rx=20)

# Constants for SYNC and COMMAND bytes
SYNC_FIELD = 0x55
COMMAND_BYTE = 0x0C  # EEPROM bulk write command

# Function to calculate checksum (XOR of all data)
def calc_checksum(command, command_length):
    sum_overflow = 0
    carry = 0
    sum = 0

    # Sum the second and third bytes (index 1 and 2 in the command)
    sum_overflow = command[1] + command[2]
    carry = sum_overflow >> 8  # Carry is the overflow beyond 8 bits
    sum = sum_overflow & 0xFF  # Keep only the lower 8 bits

    # Continue summing from index 3 to (command_length - 2)
    for i in range(3, command_length - 1):
        sum_overflow = command[i] + carry + sum
        carry = sum_overflow >> 8  # Update carry if there's overflow
        sum = sum_overflow & 0xFF  # Keep only the lower 8 bits

    # Final sum, negated (bitwise complement)
    checksum = ~(carry + sum_overflow) & 0xFF  # Ensure it is 8-bit

    return checksum


# Function to send EEPROM bulk write command
def eeprom_bulk_write():
    # Create the buffer with SYNC field and command byte
    buffer = [
        SYNC_FIELD, COMMAND_BYTE,
        # USER_DATA settings
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 
        0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 
        0x00, 0x00, 0x00, 0x00,
        # TVGAIN settings
        0xAA, 0xAA, 0xAA, 0x82, 0x08, 0x20, 0x80,
        # Other settings
        0x60, 0x8F, 0xA0, 0x04, 0x10, 0x55, 0x55, 0x19, 
        0x33, 0xEE, 0x7C, 0x4F, 0x00, 0x00, 0x09, 0x09
    ]
    
    # Add a placeholder for the checksum at the end
    buffer.append(0x00)
    
    # Calculate checksum (XOR of all data except sync byte)
    buffer[45] = calc_checksum(buffer, 46)  # Calculate checksum for 45 bytes
    
    # Convert buffer to bytes and send over UART
    command = bytes(buffer)
    uart.write(command)
    
    # Print the sent command for debugging purposes
    print("Command sent:", [hex(b) for b in command])
    
    # Wait for a short delay to ensure command is processed
    time.sleep(0.01)

# Call the function to write EEPROM data
eeprom_bulk_write()
