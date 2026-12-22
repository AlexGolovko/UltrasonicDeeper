# Datasheets: hardcore-sonar 0.4

The exact documents this board is based on. Resistors, capacitors, inductors, LEDs, diodes and connectors are left out.

The PDFs stay on the Mac and are ignored by git, because the repo is public and the documents belong to the manufacturers. To restore them, download from the links under the same file names, then run `shasum -a 256 -c SHA256SUMS` in this folder. If a link now serves a newer revision, the check fails: compare the revision before relying on it.

| File | Ref | Part | Revision | Source |
|---|---|---|---|---|
| `ESP32-C3-WROOM-02U.pdf` | U2 | Espressif ESP32-C3-WROOM-02U-N4 | v1.4 | [LCSC copy](https://datasheet.lcsc.com/datasheet/pdf/b2653ad401303324616b47b902cd0e03.pdf), [newest from Espressif](https://documentation.espressif.com/esp32-c3-wroom-02_datasheet_en.pdf) |
| `TPS63001.pdf` | U3 | TI TPS63001DRCR | SLVS520C, Oct 2015 | [TI](https://www.ti.com/lit/ds/symlink/tps63001.pdf) |
| `BQ51050B.pdf` | U8 | TI BQ51050BRHLR | SLUSB42F, Jun 2017 | [TI](https://www.ti.com/lit/ds/symlink/bq51050b.pdf) |
| `TTP233H-BA6.pdf` | U5 | Tontek TTP233H-BA6 | v1.0, 30 Dec 2020 | [LCSC copy](https://datasheet.lcsc.com/datasheet/pdf/6f5612c685ffeaea62cc8564d21239f1.pdf) |
| `IRF7343.pdf` | U7 | Infineon IRF7343TRPBF (the schematic says AUIRF7343Q, the automotive version) | PD-92547, Oct 2004 | [LCSC copy](https://datasheet.lcsc.com/datasheet/pdf/04f20f0c14145392079220187c7123a8.pdf) |
| `IRLML2244-VB.pdf` | Q6 | VBsemi IRLML2244TRPBF-VB | no date in the file | [LCSC copy](https://datasheet.lcsc.com/datasheet/pdf/584a9ee254289812f60107969131c254.pdf) |
| `2N3906S.pdf` | Q5, Q7 | KEC 2N3906S-RTK/PS | file dated Aug 2012 | [LCSC copy](https://datasheet.lcsc.com/datasheet/pdf/93ec1cc8556f47b4ab405dc545a1279f.pdf) |
| `SAM-M10Q.pdf` | U1 | u-blox SAM-M10Q (in the schematic, not wired or fitted) | UBX-22013293 R04, 19 May 2023 | [LCSC copy](https://datasheet.lcsc.com/datasheet/pdf/1ff1ce1abee9b838a0988eb10eaaf8f8.pdf) |
| `DS18B20.pdf` | off-board, hand-wired | Analog Devices (Maxim) DS18B20 | 19-7487 Rev 6, Jul 2019 | [Analog Devices](https://www.analog.com/media/en/technical-documentation/data-sheets/DS18B20.pdf), open in a browser: automated downloads are refused |

Not stored yet:

| Part | Why | Link |
|---|---|---|
| JSN-SR04T (on CN2) | No manufacturer datasheet found, only a manual for version 2.0 on third-party sites. The exact version used is not certain | [Manual, mikrocontroller.net](https://www.mikrocontroller.net/attachment/541933/JSN-SR04T-2.0.pdf) |
