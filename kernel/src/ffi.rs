use core::fmt;

#[stabby::export]
extern "C" fn kernel_disable_interrupts() -> usize {
    crate::arch::disable_interrupts_and_save()
}

#[stabby::export]
extern "C" fn kernel_enable_interrupts(flags: usize) {
    crate::arch::restore_interrupts(flags);
}

#[stabby::export(canaries)]
extern "C" fn kernel_log(
    level: u8,
    args: fmt::Arguments,
    file: stabby::str::Str,
    line: u32,
    target: stabby::str::Str,
) {
    let level = match level {
        0 => log::Level::Trace,
        1 => log::Level::Debug,
        2 => log::Level::Info,
        3 => log::Level::Warn,
        4 => log::Level::Error,
        _ => {
            log::error!("Invalid log level: {} (msg: {})", level, args);
            return;
        }
    };
    log::logger().log(
        &log::Record::builder()
            .args(args)
            .file(Some(file.as_str()))
            .line(Some(line))
            .level(level)
            .target(target.as_str())
            .build(),
    )
}

#[stabby::export]
extern "C" fn kernel_irq_lock_read() {
    crate::irq::IRQ_CONTROLLER.read_manual()
}

#[stabby::export]
extern "C" fn kernel_irq_lock_write() {
    crate::irq::IRQ_CONTROLLER.write_manual();
}

#[stabby::export]
unsafe extern "C" fn kernel_irq_unlock_read() {
    // Safety: not at all, which is why fn is also unsafe
    unsafe { crate::irq::IRQ_CONTROLLER.unlock_manual_readers() };
}

#[stabby::export]
unsafe extern "C" fn kernel_irq_unlock_write() {
    // Safety: none. even less than that of the read fn since this sets the guard to zero.
    unsafe { crate::irq::IRQ_CONTROLLER.unlock_manual_writers() };
}

#[stabby::export]
unsafe extern "C" fn kernel_irq_get() -> *mut () {
    // Safety: negative infinity. just. triple check it. and then check it twice more.
    unsafe { crate::irq::IRQ_CONTROLLER.get() }.cast()
}

#[stabby::export]
unsafe extern "C" fn kernel_irq_set_number(
    alloc: *mut (),
    number: u32,
    storage: *mut crate::irq::IrqGuardStorage,
) -> usize {
    // Safety: the alloc pointer comes from kernel_irq_get which returns the IRQ_CONTROLLER
    let controller = unsafe { &*(alloc as *const crate::irq::IrqController) };
    let Some(guard) = controller.set_number(number) else {
        return 0;
    };
    // Safety: storage is a valid pointer to IrqGuardStorage which is large enough
    unsafe {
        let storage_ptr = storage as *mut crate::irq::IrqGuard;
        storage_ptr.write(guard);
    }
    1 // success
}

#[stabby::export]
unsafe extern "C" fn kernel_irq_send_eoi(alloc: *mut ()) {
    // Safety: the alloc pointer comes from kernel_irq_get which returns the IRQ_CONTROLLER
    let controller = unsafe { &*(alloc as *const crate::irq::IrqController) };
    controller.send_eoi();
}

#[stabby::export(canaries)]
unsafe extern "C" fn kernel_irq_guard_set_handler(
    storage: *mut crate::irq::IrqGuardStorage,
    handler: *const fn(
        &mut crate::arch::CpuContext,
    ) -> crate::arch::interrupts::InterruptHandlerRet,
) {
    // Safety: storage is a valid pointer to an IrqGuard
    let guard = unsafe { &mut *(storage as *mut crate::irq::IrqGuard) };
    guard.set_handler(unsafe { *handler });
}

#[stabby::export]
unsafe extern "C" fn kernel_irq_guard_vector(storage: *const crate::irq::IrqGuardStorage) -> u8 {
    // Safety: storage is a valid pointer to an IrqGuard
    let guard = unsafe { &*(storage as *const crate::irq::IrqGuard) };
    guard.vector()
}

#[stabby::export]
unsafe extern "C" fn kernel_irq_guard_mask(storage: *mut crate::irq::IrqGuardStorage) {
    // Safety: storage is a valid pointer to an IrqGuard
    let guard = unsafe { &mut *(storage as *mut crate::irq::IrqGuard) };
    guard.mask();
}

#[stabby::export]
unsafe extern "C" fn kernel_irq_guard_unmask(storage: *mut crate::irq::IrqGuardStorage) {
    // Safety: storage is a valid pointer to an IrqGuard
    let guard = unsafe { &mut *(storage as *mut crate::irq::IrqGuard) };
    guard.unmask();
}

#[stabby::export]
unsafe extern "C" fn kernel_irq_guard_drop(storage: *mut crate::irq::IrqGuardStorage) {
    // Safety: storage is a valid pointer to an IrqGuard
    // We need to manually drop the guard
    unsafe {
        let guard = storage as *mut crate::irq::IrqGuard;
        core::ptr::drop_in_place(guard);
    }
}
