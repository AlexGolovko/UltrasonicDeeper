from machine import Pin, ADC
import uasyncio

import pins
import store

# only for GPIO5 (ADC2), which has no reliable factory calibration
correlation_factor = 0.9237


async def run():
    while True:
        save_battery_level()
        await uasyncio.sleep(300)


def save_battery_level():
    store.battery = battery_level()


def battery_level():
    adc = ADC(Pin(pins.BATTERY))
    adc.atten(ADC.ATTN_11DB)
    if pins.BATTERY != 5:
        # factory-calibrated microvolts, x2 for the divider
        return adc.read_uv() / 1000000 * 2
    # range 0-4095 for 0-3.3V
    digital_value = adc.read()
    return digital_value / 4095 * 3.3 * correlation_factor * 2
