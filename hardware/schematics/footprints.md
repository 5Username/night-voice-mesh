# Footprint Assignments (Locked Platform)

| Ref | Value        | Suggested Footprint                          | Notes |
|-----|--------------|----------------------------------------------|-------|
| U1  | ESP32-C3     | Module_ESP32-C3-MINI-1 or ESP32-C3-WROOM     | Confirm exact module variant |
| U2  | INMP441      | INMP441 (LGA / known MEMS mic footprint)     | Keep acoustic port clear |
| U3  | SX1262       | Module-specific (e.g. E22 / NiceRF style)    | RF keep-out, antenna |
| U4  | Charge Ctrl  | SOIC-8 or SOT-23-6 depending on IC           | CN3065 / similar class |
| BT1 | LiFePO4      | Battery holder or JST connector              | Protect against reverse |
| J1  | Solar input  | Terminal block 3.5/5.08 mm or JST            | Reverse polarity diode |
| U5  | Light sensor | SOT-23 / BH1750 module                       | I2C or analog |
| Y1  | Crystal      | 3225 or 210 crystal                          | If not using module crystal |

Next physical step: create the .kicad_sch with these symbols, assign footprints in CvPcb, then PCB layout with RF rules for the SX1262 section.
