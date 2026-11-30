# Schematic Sheet 5 — Sensors / Misc

## Components
- U5: Ambient light sensor (BH1750 or phototransistor + divider)
- Optional: temperature sensor
- Debug / programming header
- Status LED (used by blink task)

## Connections
- Light sensor → I2C or ADC on MCU
- LED → GPIO (blink task)
- Header: 3V3, GND, TX, RX, EN, BOOT, optional SWD if available
