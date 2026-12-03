# KiCad Drawing Checklist — First PCB

Use the existing netlist, footprint table, and five sheet notes as the source of truth.

## Order of work
1. Create symbols for the exact ESP32-C3 module, INMP441, and SX1262 module you will buy.
2. Assign footprints (see `footprints.md`).
3. Draw sheets in this order:
   - Power
   - MCU
   - Audio
   - Radio
   - Sensors / debug
4. Run ERC. Fix all errors.
5. Create PCB, set board outline from `pcb-outline.md`.
6. Place connectors and mounting holes first, then modules, then passives.
7. Route power and ground, then I2S, then SPI, then RF with reference layout.
8. Stitch RF ground, add keep-out for antenna.
9. Run DRC.
10. Generate Gerbers + drill + BOM + centroid for a prototype house.

## First PCB goals (intentionally modest)
- 2-layer acceptable for bring-up
- Hand-solderable where possible
- Test points on I2S, SPI, 3V3, battery
- U.FL or SMA for antenna during testing
