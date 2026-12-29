# COCOMO II.2000 Estimation Report — `siemens-c11`

- **Repository:** `Mr-Kumar-Abhishek/siemens-c11`
- **Model:** COCOMO II.2000 Post-Architecture (Embedded / `#![no_std]` Firmware + WASM Emulator)
- **Measured Non-Blank SLOC:** `3,327` (`3.3270 KSLOC`)

## Measured Module Breakdown

| Component | Non-Blank SLOC | KSLOC |
|---|---:|---:|
| `crates/c11-arch` | 365 | 0.3650 |
| `crates/c11-drivers` | 751 | 0.7510 |
| `crates/c11-kernel` | 548 | 0.5480 |
| `crates/c11-os` | 1,150 | 1.1500 |
| `crates/c11-sim` | 126 | 0.1260 |
| `crates/c11-wasm` | 96 | 0.0960 |
| `web/` (`index.html`, `style.css`, `app.js`) | 291 | 0.2910 |
| **Total** | **3,327** | **3.3270** |

## COCOMO II.2000 Parameters & Output

- **Scale Exponent ($E$):** $B + 0.01 \sum SF_j = 0.91 + 0.01 \times 18.97 = 1.0997$
- **Effort Multiplier ($\prod EM_i$):** `1.00` (nominal baseline)
- **Nominal Effort ($PM$):** $2.94 \times (3.3270)^{1.0997} \times 1.00 \approx 11.03\text{ Person-Months}$
- **Nominal Schedule ($TDEV$):** $3.67 \times (11.03)^{0.28 + 0.2 \times (1.0997 - 0.91)} \approx 7.87\text{ Months}$
- **Firmware Footprint:** `29,520 / 524,288` bytes (`5.63%` of 512 KB Siemens C11 internal flash)
