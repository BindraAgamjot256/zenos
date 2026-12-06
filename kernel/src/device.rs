//! Kernel device abstraction for bootloader-provided devices.
//! currently provides only the UEFI GOP Framebuffer device.

use bootloader_api::info::FrameBufferInfo;
use core::sync::atomic::{AtomicUsize, Ordering};
use kapi::{
    alloc::{CreatableKernelObject, GlobalAllocator, KernelObject},
    bus::{Device, DeviceId, DeviceResource},
};

#[derive(Debug)]
pub struct KernelFrameBuffer {
    refcount: AtomicUsize,
    info: FrameBufferInfo,
    resources: [DeviceResource; 1],
}

impl KernelFrameBuffer {
    pub fn new(fb: &'static mut [u8], info: FrameBufferInfo) -> Self {
        fb.fill(0);
        let resources = [DeviceResource::MMIO {
            base: fb.as_ptr() as usize,
            len: fb.len(),
        }];

        Self {
            refcount: AtomicUsize::new(1),
            info,
            resources,
        }
    }
}

impl KernelObject for KernelFrameBuffer {}

impl CreatableKernelObject for KernelFrameBuffer {
    type Allocator = GlobalAllocator;
}

unsafe impl kapi::alloc::RefCounted for KernelFrameBuffer {
    fn ref_count(&self) -> usize {
        self.refcount.load(Ordering::Relaxed)
    }

    fn inc_refcount(&self, ordering: Ordering) -> usize {
        self.refcount.fetch_add(1, ordering) + 1
    }

    fn dec_refcount(&self, ordering: Ordering) -> usize {
        self.refcount.fetch_sub(1, ordering) - 1
    }
}

impl Device for KernelFrameBuffer {
    fn name(&self) -> &str {
        "Kernel Frame Buffer"
    }

    fn ids(&self) -> &[DeviceId] {
        &[DeviceId::Custom("KernelFB")]
    }

    fn resources(&self) -> &[DeviceResource] {
        &self.resources
    }

    fn as_bus(&self) -> Option<kapi::alloc::boxed::KBox<dyn kapi::bus::Bus, GlobalAllocator>> {
        None
    }

    fn ioctl(&self, number: usize) -> Option<&dyn core::any::Any> {
        match number {
            0 => Some(&self.info),
            _ => None,
        }
    }
}
