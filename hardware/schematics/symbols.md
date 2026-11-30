# Schematic Symbols & Pin Intent (Locked Platform)

## U1 — ESP32-C3 Module
- Power: 3V3, GND
- I2S to INMP441: SCK (GPIO4), WS (GPIO5), SD (GPIO6)
- SPI to SX1262: MOSI (GPIO7), MISO (GPIO8), SCK (GPIO9), CS (GPIO10)
- SX1262 Busy: GPIO3
- Light sensor: I2C or ADC pin (TBD)
- UART / USB for programming

## U2 — INMP441
- VDD → 3V3
- GND
- SCK, WS, SD → ESP32-C3 I2S
- L/R tied for channel select
- Keep traces short; consider RC / ferrite for RF immunity

## U3 — SX1262 Module
- VCC → 3V3 (check module regulator needs)
- SPI + NSS + BUSY + DIO1 (TX/RX done)
- Antenna matching per module datasheet
- RF ground pour and keep-out as required

## Power
- Solar → Charge controller → LiFePO4 → 3.3 V LDO / DC-DC → system 3V3
- Provide reverse polarity and basic surge protection on solar input

## Notes
This is a text netlist + symbol intent, not a finished KiCad project.
Next step: import into KiCad 8+, assign real footprints, run ERC/DRC.
