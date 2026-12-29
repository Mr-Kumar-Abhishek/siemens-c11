const lcdLinesEl = document.getElementById("lcd-lines");
const lcdBezelEl = document.getElementById("lcd-bezel");
const icoSigEl = document.getElementById("ico-sig");
const icoFlagsEl = document.getElementById("ico-flags");
const icoBatEl = document.getElementById("ico-bat");
const handsetEl = document.getElementById("handset");
const statusEl = document.getElementById("status");

let wasm = null;

function applyCasing(colorCode) {
  const names = ["blue", "red", "grey"];
  const c = names[colorCode] || "blue";
  handsetEl.className = `handset casing-${c}`;
  document.querySelectorAll(".swatch").forEach((b) => {
    b.classList.toggle("active", b.dataset.casing === c);
  });
}

function refreshWasm() {
  if (!wasm) return;
  const ptr = wasm.c11_lcd_ptr();
  const len = wasm.c11_lcd_len();
  const bytes = new Uint8Array(wasm.memory.buffer, ptr, len);
  const decoder = new TextDecoder("ascii");
  const r0 = decoder.decode(bytes.subarray(0, 12));
  const r1 = decoder.decode(bytes.subarray(12, 24));
  const r2 = decoder.decode(bytes.subarray(24, 36));
  lcdLinesEl.textContent = `${r0}\n${r1}\n${r2}`;

  const icons = wasm.c11_icons();
  const sig = icons & 0x7;
  const bat = (icons >> 3) & 0x7;
  const flags = [];
  if (icons & (1 << 6)) flags.push("SMS");
  if (icons & (1 << 7)) flags.push("LCK");
  if (icons & (1 << 8)) flags.push("SIL");
  if (icons & (1 << 9)) flags.push("CALL");

  icoSigEl.textContent = `SIG:${sig}`;
  icoBatEl.textContent = `BAT:${bat}`;
  icoFlagsEl.textContent = flags.join(" ");

  const bl = wasm.c11_backlight() !== 0;
  lcdBezelEl.className = `lcd-bezel ${bl ? "backlight-on" : "backlight-off"}`;
  applyCasing(wasm.c11_color());
}

function pressKey(code, longPress = 0) {
  if (!wasm) return;
  wasm.c11_key(code, longPress);
  refreshWasm();
}

document.querySelectorAll(".key").forEach((btn) => {
  btn.addEventListener("click", () => {
    pressKey(Number(btn.dataset.key), 0);
  });
});

document.querySelectorAll(".swatch").forEach((btn, idx) => {
  btn.addEventListener("click", () => applyCasing(idx));
});

window.addEventListener("keydown", (e) => {
  const k = e.key.toLowerCase();
  const map = {
    "0": 0, "1": 1, "2": 2, "3": 3, "4": 4,
    "5": 5, "6": 6, "7": 7, "8": 8, "9": 9,
    "*": 10, "#": 11, q: 12, e: 13, w: 14, s: 15, c: 16, x: 17,
  };
  if (k === "l") {
    pressKey(11, 1);
  } else if (k in map) {
    pressKey(map[k], 0);
  }
});

async function boot() {
  try {
    const resp = await fetch("pkg/c11_wasm.wasm");
    if (!resp.ok) throw new Error(`HTTP ${resp.status}`);
    let instance;
    if (WebAssembly.instantiateStreaming) {
      try {
        ({ instance } = await WebAssembly.instantiateStreaming(resp.clone(), {}));
      } catch {
        const buf = await resp.arrayBuffer();
        ({ instance } = await WebAssembly.instantiate(buf, {}));
      }
    } else {
      const buf = await resp.arrayBuffer();
      ({ instance } = await WebAssembly.instantiate(buf, {}));
    }
    wasm = instance.exports;
    wasm.c11_init();
    refreshWasm();
    statusEl.textContent = "WASM OS Running (3×12 #![no_std])";
    setInterval(() => {
      wasm.c11_tick();
      refreshWasm();
    }, 1000);
  } catch (err) {
    statusEl.textContent = `Offline / Preview Mode (${err.message})`;
  }
}

boot();
