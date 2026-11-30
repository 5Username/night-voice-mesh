# Schematic Sheet 1 — MCU (ESP32-C3)

## Components
- U1: ESP32-C3 module (MINI-1 or WROOM variant)
- C1–C4: Decoupling 100 nF + bulk 10 µF on 3V3
- R1, R2: Boot strap resistors per module datasheet
- J2: USB-UART or native USB connector for programming
- Y1: optional external crystal if module does not integrate one

## Power
- 3V3 from regulator on Power sheet
- GND plane connection

## Interfaces leaving this sheet
- I2S_SCK, I2S_WS, I2S_SD → Audio sheet
- SPI_MOSI, SPI_MISO, SPI_SCK, LORA_CS, LORA_BUSY, LORA_DIO → Radio sheet
- I2C_SDA, I2C_SCL (or ADC) → Sensors sheet
- EN / BOOT pins accessible on debug header

## Notes
Keep high-speed traces short. Place decoupling next to module power pins.
