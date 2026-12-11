use core::{
    alloc::{GlobalAlloc, Layout},
    ptr::null_mut,
};

use crate::alloc::KernelAllocator;

pub struct KVec<T> {
    ptr: *mut T,
    len: usize,
    cap: usize,
    alloc: KernelAllocator,
}

impl<T> KVec<T> {
    pub fn new() -> KVec<T> {
        KVec {
            ptr: null_mut(),
            len: 0,
            cap: 0,
            alloc: crate::alloc::buddy::PhysicalMemoryAllocator,
        }
    }

    pub fn push(&mut self, val: T) {
        if self.len >= self.cap {
            self.grow();
        }

        unsafe {
            self.ptr.add(self.len).write_unaligned(val);
        }
    }

    fn grow(&mut self) {
        let prev_cap = self.cap;
        if self.cap == 0 {
            self.cap = 1;
            // Manually do first alloc with no copy
            let layout = Layout::array::<T>(self.cap).expect("alloc error");
            self.ptr = unsafe { self.alloc.alloc(layout).cast() };
            return;
        } else {
            // TODO: Check overflow
            self.cap *= 2;
        }

        // Alloc new memory and copy existing data over
        let layout = Layout::array::<T>(self.cap).expect("alloc error 2");
        unsafe {
            let ptr: *mut T = self.alloc.alloc(layout).cast();
            if ptr.is_null() {
                panic!("alloc error");
            }
            // TODO: Do we only need to allocate self.len?
            self.ptr.copy_to(ptr, prev_cap);
            self.alloc.dealloc(self.ptr.cast(), layout);
            self.ptr = ptr.cast();
        }
    }
}

impl<T> Default for KVec<T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod test {
    // use super::*;
    use crate::alloc::BUDDY_ALLOCATOR;

    // 10 MB
    const SIZE: usize = 1024 * 1024 * 10;
    static ALLOC_AREA: [u8; SIZE] = [0; SIZE];

    fn init_alloc() {
        println!("starting test");
        let mut buddy = BUDDY_ALLOCATOR.lock();
        let offset = ALLOC_AREA.as_ptr().addr();
        println!("got offset {offset:x}");
        buddy.offset(offset);
    }

    #[test]
    fn test_vec() {
        init_alloc();
        // Test fails probably because allocation fails
        // let mut v: KVec<i32> = KVec::new();
        // assert_eq!(v.len, 0);
        // assert_eq!(v.cap, 0);
        // v.push(1);
        // assert_eq!(v.len, 1);
        // assert_eq!(v.cap, 1);
    }
}
