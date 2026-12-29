ELF := target/release/c11-os
BIN := target/release/c11-os.bin
MAX_FLASH := 524288

.PHONY: all elf bin size test demo clean

all: size

elf:
	cargo build --release -p c11-os

bin: elf
	objcopy -O binary $(ELF) $(BIN)

size: bin
	@SZ=$$(wc -c < $(BIN)); \
	echo "Firmware image: $(BIN) ($$SZ / $(MAX_FLASH) bytes)"; \
	if [ "$$SZ" -gt "$(MAX_FLASH)" ]; then \
		echo "ERROR: Firmware exceeds 512 KB Siemens C11 internal flash!"; \
		exit 1; \
	fi

test:
	cargo test --workspace

demo:
	cargo run -p c11-sim -- --demo

clean:
	cargo clean
