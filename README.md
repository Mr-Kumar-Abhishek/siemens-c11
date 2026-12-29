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

## Web, Legacy Protocols & Text-Browser Testing

The `site` web artifacts support modern responsive browsers (`128×160` through `1920×1080`) with strict `Content-Security-Policy` & `Referrer-Policy` headers, as well as legacy standards:

- **HTML5**: `site/index.html` (responsive CSS + WAP 2.0 `HandheldFriendly` / `MobileOptimized` meta tags)
- **HTML 4.01 Transitional**: `site/html4.html` (zero JavaScript, strict CSP)
- **HTML 3.2 Final**: `site/html3.html` (zero CSS, zero JavaScript, classic table layout)
- **WAP 1.1 (WML)**: `site/index.wml`

### Update Package Manager & Install Text Browsers

- **Debian / Ubuntu** (also used in GitHub Actions CI):
  ```bash
  sudo apt-get update && sudo apt-get upgrade -y && sudo apt-get install -y lynx links elinks w3m w3m-img
  ```
- **Alpine Linux**:
  ```bash
  sudo apk update && sudo apk upgrade && sudo apk add --no-cache lynx links elinks w3m w3m-image
  ```

### Timed Verification

```bash
START_TS=$(date +%s)
test -x /usr/lib/w3m/w3mimgdisplay || find /usr/lib -name w3mimgdisplay | grep -q w3mimgdisplay
for f in site/index.html site/html4.html site/html3.html; do
  T0=$(date +%s%3N)
  lynx -dump -nolist -width=80 "$f" | head -n 5
  links -dump -width 80 "$f" | head -n 5
  elinks -dump -dump-width 80 -no-references "$f" | head -n 5
  w3m -dump -cols 80 "$f" | head -n 5
  T1=$(date +%s%3N)
  echo "Verified $f in $((T1 - T0)) ms"
done
python3 -c "import xml.etree.ElementTree as ET; ET.parse('site/index.wml')"
echo "Total elapsed: $(($(date +%s) - START_TS))s"
```
