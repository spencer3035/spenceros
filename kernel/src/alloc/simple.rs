use core::alloc::Allocator;

use crate::mutex::Mutex;

struct SimpleAllocator;

const MAX_ALLOCS: usize = 1024;

static ALLOC_DATA: Mutex<SimpleAllocData> = Mutex::new(SimpleAllocData::new());

impl SimpleAllocator {
    pub unsafe fn init(addr: usize, size: usize) {
        let mut data = ALLOC_DATA.lock();
        data.start_addr = addr;
        data.size = size;
    }
}

unsafe impl Allocator for SimpleAllocator {
    fn allocate(
        &self,
        layout: core::alloc::Layout,
    ) -> Result<core::ptr::NonNull<[u8]>, core::alloc::AllocError> {
        let mut data = ALLOC_DATA.lock();
        let mut next_free = 0;
        data.alloc_sizes
            .iter()
            .take(data.num_allocs)
            .for_each(|alloc_size| next_free += alloc_size);

        todo!()
    }

    unsafe fn deallocate(&self, ptr: core::ptr::NonNull<u8>, layout: core::alloc::Layout) {
        todo!()
    }
}

struct SimpleAllocData {
    start_addr: usize,
    size: usize,
    num_allocs: usize,
    alloc_sizes: [usize; MAX_ALLOCS],
    alloc_addrs: [usize; MAX_ALLOCS],
}

pub struct SingleAlloc {
    addr: usize,
    size: usize,
}

impl SimpleAllocData {
    const fn new() -> Self {
        Self {
            start_addr: 0,
            size: 0,
            num_allocs: 0,
            alloc_sizes: [0; MAX_ALLOCS],
        }
    }
}
