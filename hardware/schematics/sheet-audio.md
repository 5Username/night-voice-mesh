# Schematic Sheet 2 — Audio (INMP441)

## Components
- U2: INMP441 MEMS microphone
- Optional: small ferrite / RC on power for RF immunity
- Acoustic port keep-out on PCB and enclosure

## Connections
- VDD → 3V3
- GND → GND
- SCK → I2S_SCK (MCU)
- WS  → I2S_WS (MCU)
- SD  → I2S_SD (MCU)
- L/R → GND or 3V3 for channel select

## Layout
- Short traces from mic to MCU
- No digital switching lines under the mic
- Mark acoustic port on silkscreen / courtyard
