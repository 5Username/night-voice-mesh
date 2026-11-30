# KiCad Schematic & PCB Outline — Expanded Notes

## Schematic Sheets (recommended structure)
1. **MCU** — ESP32-C3 module, decoupling, boot straps, USB-UART or native USB, crystal if required.
2. **Audio** — INMP441 with short I2S traces, optional RC / ferrite, acoustic port keep-out.
3. **Radio** — SX1262 module, SPI, BUSY, DIO, RF path to antenna connector or chip antenna, ground vias.
4. **Power** — Solar input protection → charge controller → LiFePO4 → 3.3 V regulator → power flags.
5. **Sensors** — Ambient light sensor (I2C or analog), optional temperature.

## Basic PCB Outline Intent
- Form factor: small outdoor node, roughly 60–80 mm × 40–60 mm (exact size driven by battery + solar connector).
- Layer stack: 2-layer acceptable for prototype; 4-layer preferred if RF isolation needed.
- Keep analog mic section and RF section physically separated.
- Solid ground pour under SX1262 with stitching vias.
- Mounting holes for enclosure posts.
- Antenna clearance zone marked on silk / courtyard.

## ERC / DRC Priorities
- 3V3 and GND connectivity to every IC.
- I2S and SPI length matching not critical at these rates but keep short.
- No copper in antenna keep-out.
- Adequate creepage on solar input.

## Next concrete KiCad steps
1. Create symbols for the exact module variants chosen.
2. Assign footprints from `footprints.md`.
3. Draw the five logical sheets.
4. Run ERC.
5. Create PCB, import netlist, draw board outline, place, route critical nets first (RF, power, I2S).
