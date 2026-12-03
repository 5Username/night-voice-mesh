# ESP32-C3 + INMP441 Bring-up Guide

This is an engineering procedure, not a claim that bring-up is complete.

## Required hardware
- ESP32-C3 module or dev board with accessible GPIOs
- INMP441 breakout
- USB-UART (if module has no native USB)
- Breadboard / wiring for initial test
- Optional: logic analyzer or oscilloscope for I2S

## Toolchain
```bash
# Install Rust ESP toolchain (one-time)
cargo install espup
espup install
. $HOME/export-esp.sh

rustup target add riscv32imc-unknown-none-elf
cargo install cargo-espflash espflash
```

## Wiring (initial test — adjust to your PCB later)
| INMP441 | ESP32-C3 GPIO (example) |
|---------|--------------------------|
| VDD     | 3V3                      |
| GND     | GND                      |
| SCK     | GPIO4                    |
| WS      | GPIO5                    |
| SD      | GPIO6                    |
| L/R     | GND                      |

## Firmware steps
1. Confirm blink task runs (LED on GPIO8 or board LED).
2. Enable I2S in Philips standard, ~16 kHz, 16- or 32-bit.
3. Use DMA into a short ring buffer (e.g. 512–1024 samples).
4. Copy one analysis window, run `dsp::extract_features`, discard the window.
5. Confirm with a known acoustic stimulus (clap, tone) that features change — do **not** log or transmit raw samples.

## Success criteria for this phase
- Stable boot + blink
- I2S clock and data visible on scope / analyzer
- Feature vector values respond to real sound
- No raw PCM ever written to flash, UART, or radio

## Power note
Measure current in night-mode sampling vs deep sleep. No targets claimed here.
