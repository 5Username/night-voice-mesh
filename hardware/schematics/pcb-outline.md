# Basic PCB Outline

```
+------------------------------------------+
|  [Solar in]                     [Ant.] |
|                                          |
|   Charge + Battery area                  |
|                                          |
|   ESP32-C3                  SX1262       |
|                                          |
|   INMP441 (edge, acoustic port)          |
|                                          |
|   Light sensor                           |
|                                          |
|  [Prog / Debug header]                   |
+------------------------------------------+
```

- Board outline: rounded rectangle, mounting holes at corners.
- Acoustic port on one short edge, sealed with hydrophobic mesh in enclosure.
- Antenna on opposite edge or U.FL + external.
- Keep solar connector and battery on the same edge for wiring simplicity.
