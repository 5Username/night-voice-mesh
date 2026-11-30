# Schematic Stubs

KiCad project files will live here. Until the first full schematic is drawn, the intended blocks are:

1. ESP32-C3 minimum system (crystal, flash, USB-UART or native USB if applicable, decoupling).
2. INMP441 I2S microphone (WS, SCK, SD, L/R, Vdd, Gnd) with short traces and optional RFI filtering.
3. SX1262 LoRa module on SPI + DIO control lines + antenna matching note.
4. Solar input → charge controller → LiFePO4 cell → 3.3 V regulator to MCU and peripherals.
5. Ambient light sensor (I2C or analog) for night-mode gating.
6. Programming / debug header.

Priority: keep analog/digital grounds clean around the microphone and maintain LoRa RF layout rules.
