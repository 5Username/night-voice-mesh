# BOM Candidates (Locked Research Baseline)

**Status:** Research baseline locked for firmware targeting. Not a production BOM. No performance, range, power, or cost claims.

## Locked Reference Platform (for firmware development)

| Role              | Candidate                          | Notes |
|-------------------|------------------------------------|-------|
| MCU               | ESP32-C3 (RISC-V)                  | Good open Rust support via esp-hal / embassy-esp. Low cost, sufficient SRAM for modest DSP + small model. Wi-Fi/BLE available but primary long-range path is external LoRa. |
| MEMS Microphone   | INMP441 (or equivalent I2S MEMS)   | Digital I2S output. Common, decent SNR for environmental sensing. Analog alternatives possible later. |
| LoRa Radio        | SX1262 (or SX1276) module          | Widely available, open driver ecosystem, suitable for low-power long-range metadata mesh. |
| Solar / Power     | Small solar panel + LiFePO4 cell + simple charge controller (e.g. based on CN3065 / TP4056-class or better) | Night operation after daytime harvest. Exact sizing deferred to measurements. |
| Night gating      | Ambient light sensor (e.g. BH1750 or simple phototransistor) or RTC schedule | Prefer hardware light sensor for true night-only sampling. |
| Enclosure         | IP54+ outdoor box, vented for mic, solar on top | Theft and weather resistance critical in village/river-valley use. |

Alternative MCU families under consideration for later comparison: STM32WL (integrated LoRa), nRF52840, RP2040 + external LoRa. ESP32-C3 chosen first because of mature Rust embassy support and cost.

All selections are provisional and subject to open-hardware audit and real power measurements.
