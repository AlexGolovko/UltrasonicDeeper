# Datasheets: hardcore-sonar 0.5

Only the parts that are new in 0.5. For everything else, see the [0.4 datasheets](../../hardcore-sonar-0.4/datasheets/README.md), which also explains how the PDFs are stored and checked.

| File | Ref | Part | Revision | Source |
|---|---|---|---|---|
| `AO3400A.pdf` | Q8 | Alpha & Omega AO3400A | Rev 3, Dec 2011 | [LCSC copy](https://datasheet.lcsc.com/datasheet/pdf/130876b936da464599428c58fd8de8f6.pdf) |
| `AO3401A.pdf` | Q6, Q9 | Alpha & Omega AO3401A | Rev 3.1, Dec 2023 | [LCSC copy](https://datasheet.lcsc.com/datasheet/pdf/fee353dd1e9e0bc90b295f14f381aa4c.pdf) |
| `MMBT3906.pdf` | Q5, Q7 | hongjiacheng MMBT3906 (C7420354) | Rev 2.0, file dated Mar 2025 | [LCSC copy](https://datasheet.lcsc.com/datasheet/pdf/660fe8d678de859b4adc55e0fcda7a21.pdf) |
| `ATGM336H-6N-74.pdf` | U1 | ZHONGKEWEI ATGM336H-6N-74 (C5804601), in Chinese | file dated Jan 2023 | [LCSC copy](https://datasheet.lcsc.com/datasheet/pdf/9287993291397729989947e0c346d6d5.pdf) |
| `SDCL1608C68NJTDF.pdf` | L2 | Sunlord SDCL1608C68NJTDF (C13415), SDCL-D series | 19 May 2025 | [LCSC page](https://www.lcsc.com/datasheet/lcsc_datasheet_2310301641_Sunlord-SDCL1608C68NJTDF_C13415.pdf) |
| `U.FL-R-SMT-1.pdf` | J1 | Hirose U.FL-R-SMT-1(80) (C88374) | not checked | [LCSC copy](https://datasheet.lcsc.com/datasheet/pdf/ade8681cf25347ad817fa65440db6a2c.pdf) |
| `FNR4020S2R2MT.pdf` | L1 | cjiang FNR4020S2R2MT (C167825), FNR series; the table lists it as `FNR4020S2R2NT` (±30 %) | file dated Mar 2019 | [LCSC copy](https://datasheet.lcsc.com/datasheet/pdf/a0b12ba9dfe6b9e66b6bb852b7c71c03.pdf) |
| `GZ1608D601TF.pdf` | FB1 | Sunlord GZ1608D601TF (C1002), GZ series | 19 Jun 2024 | [JLCPCB copy](https://jlcpcb.com/api/file/downloadByFileSystemAccessId/8579709915071365120) |

U3 TPS63000DRCR (C24966) has no file here: the 0.4 file `TPS63001.pdf` (TI SLVS520C) covers TPS63000, TPS63001 and TPS63002.

Do not use these 0.4 datasheets for 0.5, because the parts are gone or not fitted:

| 0.4 part | In 0.5 |
|---|---|
| IRF7343 (U7) | AO3400A (Q8) + AO3401A (Q9) |
| IRLML2244-VB (Q6) | AO3401A |
| 2N3906S (Q5, Q7) | MMBT3906 |
| SAM-M10Q (U1) | ATGM336H-6N-74 |
| CMP321609UD2R2MT (L1) | FNR4020S2R2MT |
