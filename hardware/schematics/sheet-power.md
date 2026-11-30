# Schematic Sheet 4 — Power

## Components
- J1: Solar input connector
- D1: Reverse polarity protection
- U4: Charge controller (LiFePO4 compatible)
- BT1: LiFePO4 cell / pack
- U6: 3.3 V regulator (LDO or DC-DC)
- Bulk + high-frequency decoupling

## Flow
Solar → protection → charge controller → battery → regulator → 3V3 rail

## Notes
- Provide test points for battery voltage and 3V3
- Consider fuel-gauge or simple ADC sense for battery status reporting later
