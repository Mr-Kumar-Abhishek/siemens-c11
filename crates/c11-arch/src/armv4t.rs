/// Siemens C11 (1998 GSM baseband, Siemens C166/PMB2850-class) platform metadata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SiemensC11PlatformInfo {
    pub cpu_name: &'static str,
    pub clock_hz: u32,
    pub flash_base: usize,
    pub flash_bytes: usize,
    pub sram_base: usize,
    pub sram_bytes: usize,
}

pub const SIEMENS_C11_INFO: SiemensC11PlatformInfo = SiemensC11PlatformInfo {
    cpu_name: "Siemens C166/PMB2850-class GSM Baseband",
    clock_hz: 13_000_000,
    flash_base: 0x0000_0000,
    flash_bytes: 524_288,
    sram_base: 0x0200_0000,
    sram_bytes: 65_536,
};

#[cfg(all(target_arch = "arm", not(test)))]
core::arch::global_asm!(
    r#"
.section .vectors, "ax"
.global _start
_start:
    b _c11_reset
    b _c11_undef
    b _c11_swi
    b _c11_pabort
    b _c11_dabort
    nop
    b _c11_irq
    b _c11_fiq

.section .text.boot, "ax"
_c11_reset:
    mrs r0, cpsr
    orr r0, r0, #0xC0
    msr cpsr_c, r0
    ldr sp, =__stack_top
    bl  kernel_main
1:
    b   1b

_c11_undef:
_c11_swi:
_c11_pabort:
_c11_dabort:
_c11_irq:
_c11_fiq:
    b .
"#
);

#[inline(always)]
pub fn wait_for_interrupt() {
    core::hint::spin_loop();
}

#[inline(always)]
pub fn disable_irqs() {
    #[cfg(all(target_arch = "arm", not(test)))]
    unsafe {
        core::arch::asm!(
            "mrs {0}, cpsr",
            "orr {0}, {0}, #0x80",
            "msr cpsr_c, {0}",
            out(reg) _,
            options(nomem, nostack)
        );
    }
}

#[inline(always)]
pub fn enable_irqs() {
    #[cfg(all(target_arch = "arm", not(test)))]
    unsafe {
        core::arch::asm!(
            "mrs {0}, cpsr",
            "bic {0}, {0}, #0x80",
            "msr cpsr_c, {0}",
            out(reg) _,
            options(nomem, nostack)
        );
    }
}
