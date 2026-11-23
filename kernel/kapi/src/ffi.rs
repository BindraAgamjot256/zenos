// required methods for integration:
// 1. kernel CS getter
// 2. kernel DS getter
// 3. interrupt disable
// 4. interrupt enable
// 5. kernel log
// 6. IRQ allocation stuff. lots of stuff.
//

use crate::arch::CpuContext;
use crate::arch::interrupts::InterruptHandlerRet;
use crate::irq::IrqGuardStorage;

unsafe extern "C" {
    pub(crate) safe fn kernel_disable_interrupts() -> usize;
    pub(crate) safe fn kernel_enable_interrupts(flags: usize);

    cfg_select! {
        target_arch = "x86_64" => {
            pub(crate) safe fn kernel_get_cs() -> u16;
            pub(crate) safe fn kernel_get_ds() -> u16;
        }
        _ => {}
    }

    #[allow(improper_ctypes)]
    pub safe fn kernel_log(
        level: u8,
        args: core::fmt::Arguments,
        file: stabby::str::Str,
        line: u32,
        target: stabby::str::Str,
    );

    pub(crate) safe fn kernel_irq_lock_read();
    pub(crate) safe fn kernel_irq_lock_write();
    pub(crate) unsafe fn kernel_irq_unlock_read();
    pub(crate) unsafe fn kernel_irq_unlock_write();
    pub(crate) unsafe fn kernel_irq_get() -> *mut ();

    // IRQ allocation and management. all methods are unsafe since they deal in raw ptrs.
    pub(crate) unsafe fn kernel_irq_set_number(
        alloc: *mut (),
        number: u32,
        storage: *mut IrqGuardStorage,
    ) -> usize;
    pub(crate) unsafe fn kernel_irq_send_eoi(alloc: *mut ());
    #[allow(improper_ctypes)]
    pub(crate) unsafe fn kernel_irq_guard_set_handler(
        storage: *mut IrqGuardStorage,
        handler: *const fn(&mut CpuContext) -> InterruptHandlerRet,
    );
    pub(crate) unsafe fn kernel_irq_guard_vector(storage: *const IrqGuardStorage) -> u8;
    pub(crate) unsafe fn kernel_irq_guard_mask(storage: *mut IrqGuardStorage);
    pub(crate) unsafe fn kernel_irq_guard_unmask(storage: *mut IrqGuardStorage);
    pub(crate) unsafe fn kernel_irq_guard_drop(storage: *mut IrqGuardStorage);
}
