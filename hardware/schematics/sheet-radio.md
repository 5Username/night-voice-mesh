# Schematic Sheet 3 — Radio (SX1262)

## Components
- U3: SX1262 LoRa module
- Antenna: U.FL connector or chip antenna with matching network per module datasheet
- Decoupling on VCC

## Connections
- SPI → MCU
- NSS (CS), BUSY, DIO1, RESET → MCU GPIOs
- Antenna port → matching → antenna

## RF Rules
- Solid ground under module
- Stitching vias around RF section
- Keep-out zone for antenna
- Follow module vendor reference layout as closely as possible
