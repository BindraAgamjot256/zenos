use core::marker::PhantomData;

pub struct KRwLock<T, L: RwLockLocker<T>> {
    locker: L,
    _ph: PhantomData<T>,
}

pub struct ReadGuard<'a, T, L: RwLockLocker<T>> {
    lock: &'a KRwLock<T, L>,
    _ph: PhantomData<T>,
}

pub struct WriteGuard<'a, T, L: RwLockLocker<T>> {
    lock: &'a KRwLock<T, L>,
    _ph: PhantomData<T>,
}

impl<T, L> KRwLock<T, L>
where
    L: RwLockLocker<T>,
{
    pub const fn new(locker: L) -> Self {
        Self {
            locker,
            _ph: PhantomData,
        }
    }

    pub fn read<'a>(&'a self) -> ReadGuard<'a, T, L> {
        self.locker.read();
        ReadGuard {
            lock: self,
            _ph: PhantomData,
        }
    }

    pub fn write<'a>(&'a self) -> WriteGuard<'a, T, L> {
        self.locker.write();
        WriteGuard {
            lock: self,
            _ph: PhantomData,
        }
    }
}

pub trait RwLockLocker<T>: Sized {
    fn read(&self);
    fn write(&self);
    fn unlock_read(&self);
    fn unlock_write(&self);

    unsafe fn get(&self) -> *mut T;
}

impl<'a, T, L: RwLockLocker<T>> core::ops::Deref for ReadGuard<'a, T, L> {
    type Target = T;

    fn deref(&self) -> &'a Self::Target {
        unsafe { &*self.lock.locker.get() }
    }
}

impl<'a, T, L: RwLockLocker<T>> core::ops::Drop for ReadGuard<'a, T, L> {
    fn drop(&mut self) {
        self.lock.locker.unlock_read();
    }
}

impl<'a, T, L: RwLockLocker<T>> core::ops::Drop for WriteGuard<'a, T, L> {
    fn drop(&mut self) {
        self.lock.locker.unlock_write();
    }
}

impl<'a, T, L: RwLockLocker<T>> core::ops::DerefMut for WriteGuard<'a, T, L> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        unsafe { &mut *self.lock.locker.get() }
    }
}

impl<'a, T, L: RwLockLocker<T>> core::ops::Deref for WriteGuard<'a, T, L> {
    type Target = T;

    fn deref(&self) -> &'a Self::Target {
        unsafe { &*self.lock.locker.get() }
    }
}
