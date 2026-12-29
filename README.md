# Siemens C11 Bare-Metal & WASM Rust OS (`siemens-c11`)

**Live Web Emulator:** [https://mr-kumar-abhishek.github.io/siemens-c11/](https://mr-kumar-abhishek.github.io/siemens-c11/)  
**COCOMO II.2000 Report:** [docs/COCOMO-2000-REPORT.md](docs/COCOMO-2000-REPORT.md) · [Interactive Dashboard](https://mr-kumar-abhishek.github.io/siemens-c11/cocomo.html)

A freestanding `#![no_std]` `#![no_main]` operating system kernel, bare-metal firmware image, interactive terminal simulator, and WebAssembly browser emulator written in Rust (zero external crates) modeled strictly on the **1998 Siemens C11** specifications from [`https://m.gsmarena.com/siemens_c11-85.php`](https://m.gsmarena.com/siemens_c11-85.php).

## Target Specifications

| Subsystem | Siemens C11 Specification | Rust OS Implementation |
|---|---|---|
| **Platform / CPU** | 1998 GSM baseband (Siemens C166 / PMB2850-class) | Freestanding `#![no_std]` `#![no_main]` boot & linker scripts (`AArch64` native build + `ARMv4T` cross target) |
| **Display** | Alphanumeric monochrome LCD, **3 lines × 12 characters**, fixed status icons, green backlight | `AlphaLcd` (`3×12` ASCII buffer + packed `StatusIcons` + backlight control) |
| **Memory & Storage** | **512 KB** internal NOR flash (`128 × 4 KB` sectors), **64 KB** SRAM, **no card slot** | Static SRAM `MemoryBudget` + `C11Fs` CRC32 flash store |
| **Quotas** | Phonebook: **50** entries; Call records: **5** dialed / **4** received / **4** missed; SMS: **15** | Strictly enforced fixed-capacity tables in `c11-kernel` |
| **Network & SIM** | 2G **GSM 1800** only, **Mini-SIM** (no GPRS, no EDGE) | Single-band `Gsm1800Modem` + ISO-7816 Mini-SIM state machine |
| **Sound** | Monophonic piezo buzzer (no loudspeaker, no 3.5 mm jack, **no vibration**, no composer) | `MonoBuzzer` with 5 preloaded Siemens ringtones + silent mode |
| **Connectivity** | No WLAN, Bluetooth, GPS, IR, Radio, or USB | Proprietary Siemens bottom service-port UART FIFO (`AT`, `ATI`, `AT+CGMM`, `AT+CSQ`, `AT+CBC`, `AT+CPBR=?`) |
| **Features** | **20 languages**, multi-tap SMS (no T9), **no clock/alarm**, **no camera**, **no games**, **Blue / Red / Grey** casing | 20-language 12-char-safe UI table, monotonic tick timer, 3 casing themes |
| **Battery** | Removable **Ni-MH 700 mAh** (up to **80 h** standby, **5 h** talk time) | `PmuDriver` + 700 mAh Ni-MH discharge model |

## Workspace Crates

| Crate | `no_std` | Purpose |
|---|---|---|
| `c11-arch` | Yes | `_start` boot assembly, `VBAR_EL1` & ARMv4T vectors, volatile MMIO, `-nostdlib` intrinsics |
| `c11-drivers` | Yes | `3×12` `AlphaLcd`, 18-key keypad, 512 KB NOR flash, GSM 1800 + Mini-SIM, `MonoBuzzer`, Ni-MH 700 mAh PMU, service UART |
| `c11-kernel` | Yes | 12-slot priority scheduler, `EventQueue<32>`, 1 kHz monotonic `SysTimer`, `MemoryBudget`, `C11Fs` |
| `c11-os` | Yes | `#![no_std]` `#![no_main]` firmware (`kernel_main`, 20-language UI, multi-tap SMS, AT parser) |
| `c11-sim` | Host (`std`) | Interactive terminal LCD simulator (`--demo` and interactive modes) |
| `c11-wasm` | `wasm32` `no_std` | C-ABI WebAssembly bindings for `web/` |

## Build & Verify

```bash
# Run all workspace unit tests
make test

# Run the interactive terminal simulator demo
make demo

# Build freestanding bare-metal ELF and 512 KB-constrained raw binary
make size

# Inspect ELF headers and sections
readelf -h -l -S target/release/c11-os
```

## License

Licensed under **GNU General Public License v2.0** (`GPL-2.0-only`). See [LICENSE](LICENSE).
