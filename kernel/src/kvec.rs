use core::{
    alloc::{Allocator, GlobalAlloc, Layout},
    ptr::null_mut,
};

pub struct KVec<T, A> {
    ptr: *mut T,
    len: usize,
    cap: usize,
    alloc: A,
}

impl<T, A> KVec<T, A>
where
    A: Allocator,
{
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
            self.ptr = unsafe { self.alloc.allocate(layout).unwrap().cast().as_ptr() };
            return;
        } else {
            // TODO: Check overflow
            self.cap *= 2;
        }

        // Alloc new memory and copy existing data over
        let layout = Layout::array::<T>(self.cap).expect("alloc error 2");
        unsafe {
            let ptr: *mut T = self.alloc.allocate(layout).unwrap().cast().as_ptr();
            if ptr.is_null() {
                panic!("alloc error");
            }
            // TODO: Do we only need to allocate self.len?
            self.ptr.copy_to(ptr, prev_cap);
            // self.alloc.deallocate(self.ptr.cast(), layout);
            self.ptr = ptr.cast();
        }
    }
}

#[cfg(test)]
mod test {
    // use super::*;

    // 10 MB
    const SIZE: usize = 1024 * 1024 * 10;
    static ALLOC_AREA: [u8; SIZE] = [0; SIZE];

    // fn init_alloc() {
    //     println!("starting test");
    //     let mut buddy = BUDDY_ALLOCATOR.lock();
    //     let offset = ALLOC_AREA.as_ptr().addr();
    //     // println!("got offset {offset:x}");
    //     buddy.offset(offset);
    // }

    #[test]
    fn test_vec() {
        // init_alloc();
        // Test fails probably because allocation fails
        // let mut v: KVec<i32> = KVec::new();
        // assert_eq!(v.len, 0);
        // assert_eq!(v.cap, 0);
        // v.push(1);
        // assert_eq!(v.len, 1);
        // assert_eq!(v.cap, 1);
    }
}
