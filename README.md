# Siemens C11 Bare-Metal Capability Micro-Kernel OS (`siemens-c11`)

**Project Page:** [https://mr-kumar-abhishek.github.io/siemens-c11/](https://mr-kumar-abhishek.github.io/siemens-c11/)  
**COCOMO II.2000 Report:** [docs/COCOMO-2000-REPORT.md](docs/COCOMO-2000-REPORT.md) · [Web Report](https://mr-kumar-abhishek.github.io/siemens-c11/#cocomo)

A freestanding, zero-dependency `#![no_std]` `#![no_main]` capability micro-kernel operating system and bare-metal firmware image written in Rust, modeled strictly on the **1998 Siemens C11** specifications from [`https://m.gsmarena.com/siemens_c11-85.php`](https://m.gsmarena.com/siemens_c11-85.php).

## 4-Crate Capability Micro-Kernel Architecture

| Crate | Purpose |
|---|---|
| `c11-arch` | `_start` boot assembly, `VBAR_EL1` & ARMv4T vector tables, volatile MMIO wrappers, `-nostdlib` intrinsics |
| `c11-drivers` | `3×12` `AlphaLcd` + status icons + green backlight, 18-key keypad, 512 KB NOR flash, single-band GSM 1800 + Mini-SIM, `MonoBuzzer` (no vibration), Ni-MH 700 mAh PMU (`80h`/`5h`), service UART |
| `c11-kernel` | Least-privilege `CapSet`, bounded FIFO `IpcEndpoint<16>`, `IrqRing<16>`, `SramBudget` (64 KB), priority `Scheduler<8>`, monotonic `SysTimer` (no clock/alarm), `C11Fs` (`50` contacts, `5/4/4` call logs, `15` SMS) |
| `c11-os` | `#![no_std]` `#![no_main]` `kernel_main() -> !` firmware, 4 capability-isolated user-space servers (`C11System`), 20-language UI, classic multi-tap SMS, AT diagnostics |

## Build & Verify

```bash
make test
make size
readelf -h -l -S target/release/c11-os
```

## License

Licensed under **GNU General Public License v2.0** (`GPL-2.0-only`). See [LICENSE](LICENSE).
