use crate::arch::{CpuContext, interrupts::InterruptHandlerRet};
use crate::ffi;
use crate::internal::krwlock::{KRwLock, RwLockLocker};

pub struct KernelIrqAllocator;

pub struct IrqGuardLocker;

impl RwLockLocker<KernelIrqAllocator> for IrqGuardLocker {
    fn read(&self) {
        ffi::kernel_irq_lock_read();
    }

    fn write(&self) {
        ffi::kernel_irq_lock_write();
    }

    fn unlock_read(&self) {
        unsafe { ffi::kernel_irq_unlock_read() };
    }

    fn unlock_write(&self) {
        unsafe { ffi::kernel_irq_unlock_write() };
    }

    unsafe fn get(&self) -> *mut KernelIrqAllocator {
        unsafe { ffi::kernel_irq_get() }.cast()
    }
}

impl KernelIrqAllocator {
    /// Allocates an IRQ vector for the given hardware interrupt number and returns a guard.
    pub fn set_number(&self, number: u32) -> Option<IrqGuard> {
        let mut storage = IrqGuardStorage::default();
        let handle = unsafe {
            ffi::kernel_irq_set_number(self as *const _ as *mut (), number, &mut storage)
        };
        if handle == 0 {
            None
        } else {
            Some(IrqGuard { storage })
        }
    }

    /// Sends an End of Interrupt signal to the interrupt controller.
    pub fn send_eoi(&self) {
        unsafe { ffi::kernel_irq_send_eoi(self as *const _ as *mut ()) };
    }
}

/// Opaque storage for an IrqGuard, sized to hold the kernel's IrqGuard.
/// This avoids heap allocation by storing the guard inline.
#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct IrqGuardStorage([u8; 32]);

/// A guard representing an allocated IRQ vector.
/// The IRQ remains allocated for the lifetime of this guard.
pub struct IrqGuard {
    storage: IrqGuardStorage,
}

impl IrqGuard {
    /// Sets the interrupt handler for this IRQ.
    pub fn set_handler(&mut self, handler: fn(&mut CpuContext) -> InterruptHandlerRet) {
        unsafe { ffi::kernel_irq_guard_set_handler(&mut self.storage, &raw const handler) };
    }

    /// Returns the IRQ vector number.
    pub fn vector(&self) -> u8 {
        unsafe { ffi::kernel_irq_guard_vector(&self.storage) }
    }

    /// Masks the interrupt at the controller.
    pub fn mask(&mut self) {
        unsafe { ffi::kernel_irq_guard_mask(&mut self.storage) };
    }

    /// Unmasks the interrupt at the controller.
    pub fn unmask(&mut self) {
        unsafe { ffi::kernel_irq_guard_unmask(&mut self.storage) };
    }
}

impl Drop for IrqGuard {
    fn drop(&mut self) {
        unsafe { ffi::kernel_irq_guard_drop(&mut self.storage) };
    }
}

pub static IRQ_CONTROLLER: KRwLock<KernelIrqAllocator, IrqGuardLocker> =
    KRwLock::new(IrqGuardLocker);
