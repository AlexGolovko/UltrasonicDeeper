#!/usr/bin/env python3
"""Receives the blocks of the sampling test from the float and reports losses.

    python3 check_samples.py [seconds]      default 600
    python3 check_samples.py --self-test
"""
import base64
import os
import socket
import struct
import sys
import time

HOST, PORT = "192.168.4.1", 5000
BLOCK_BYTES = 4 + 2250 * 2
BLOCKS_PER_SECOND = 10


def check(blocks):
    """Returns (received, missing, wrong size)."""
    received = missing = wrong_size = 0
    expected = None
    for block in blocks:
        received += 1
        if len(block) != BLOCK_BYTES:
            wrong_size += 1
            print(f"wrong size: {len(block)} bytes")
        if len(block) < 4:
            continue
        number = struct.unpack_from("<I", block)[0]
        if expected is not None and number != expected:
            print(f"gap: expected block {expected}, got {number}")
            missing += max(number - expected, 0)
        expected = number + 1
    return received, missing, wrong_size


def read_blocks(seconds):
    with socket.create_connection((HOST, PORT), timeout=5) as sock:
        key = base64.b64encode(os.urandom(16)).decode()
        sock.sendall(
            f"GET /samples HTTP/1.1\r\nHost: {HOST}:{PORT}\r\nUpgrade: websocket\r\n"
            f"Connection: Upgrade\r\nSec-WebSocket-Key: {key}\r\n"
            "Sec-WebSocket-Version: 13\r\n\r\n".encode()
        )
        stream = sock.makefile("rb")
        status = stream.readline()
        if b" 101 " not in status:
            sys.exit(f"no websocket: {status!r}")
        while stream.readline() not in (b"\r\n", b""):
            pass
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            head = stream.read(2)
            if len(head) < 2:
                print("connection closed by the float")
                return
            length = head[1] & 0x7F
            if length == 126:
                length = struct.unpack(">H", stream.read(2))[0]
            elif length == 127:
                length = struct.unpack(">Q", stream.read(8))[0]
            data = stream.read(length)
            if head[0] & 0x0F == 2:  # binary
                yield data


def self_test():
    def block(number):
        return struct.pack("<I", number) + bytes(BLOCK_BYTES - 4)

    assert check([block(n) for n in range(5, 15)]) == (10, 0, 0)
    assert check([block(n) for n in range(10) if n != 4]) == (9, 1, 0)
    assert check([block(0), block(1)[:-2], block(2)]) == (3, 0, 1)
    print("self-test passed")


if __name__ == "__main__":
    if sys.argv[1:] == ["--self-test"]:
        self_test()
        sys.exit()
    seconds = int(sys.argv[1]) if len(sys.argv) > 1 else 600
    received, missing, wrong_size = check(read_blocks(seconds))
    print(f"{received} blocks (about {seconds * BLOCKS_PER_SECOND} expected), "
          f"{missing} missing, {wrong_size} with a wrong size")
    sys.exit(received == 0 or missing > 0 or wrong_size > 0)
