# Enclosure & Solar Mechanical Prototype Notes

## Goals
- Outdoor use in village / river-valley environments
- Protect electronics from rain, dust, insects
- Provide acoustic path for the MEMS microphone
- Mount small solar panel with reasonable orientation
- Deter casual theft / tampering
- Allow battery replacement

## Suggested prototype approach (low cost)
1. Off-the-shelf IP65 or IP66 ABS/polycarbonate box as starting point.
2. Machine or 3D-print a microphone port with hydrophobic mesh (or sintered PTFE) and a drip loop / labyrinth so water cannot pool on the membrane.
3. Solar panel on the lid or a small external bracket; use UV-stable adhesive or screws with sealing washers.
4. Internal standoffs for the PCB; foam or silicone gasket under the lid.
5. Desiccant pack optional for humid climates.
6. External markings limited; avoid advertising “microphone” or “sensor” on the outside.

## Solar sizing (process, not a claim)
- Measure night-time average current of the finished node (MCU + mic sampling duty + radio).
- Measure expected peak sun hours at the deployment latitude/season.
- Choose panel wattage and LiFePO4 capacity with margin for several days of poor sun.
- Include a low-voltage disconnect or firmware brown-out behavior.

## Theft / tampering
- Non-standard fasteners or tamper-evident seals.
- Placement height / location policy left to the authorized operator.
- Optional: simple case-open switch that can emit a one-time metadata alert.

## Next physical steps
- Cardboard or 3D-printed mockup for acoustic port testing
- First sealed prototype with off-the-shelf box + panel
- Environmental smoke test (humidity, temperature cycle) before any pilot
