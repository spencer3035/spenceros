use core::alloc::Layout;

struct SimpleAllocator {
    // 1 Kb
    arena: [u8; 1024],
    mask: BitMask<{ 1024 / 64 / 8 }>,
}

enum AllocError {
    OutOfRange,
}

struct BitMask<const N: usize> {
    mask: [u64; N],
}

impl<const N: usize> BitMask<N> {
    const MAX_ALLOC: usize = N * 8 * 64;

    const fn max_alloc() -> usize {
        Self::MAX_ALLOC
    }

    pub fn set(&mut self, addr: usize, size: usize) -> Result<(), AllocError> {
        if addr + size > Self::MAX_ALLOC {
            return Err(AllocError::OutOfRange);
        }
        let start_ii = addr / 64;
        Ok(())
    }
}

impl SimpleAllocator {
    fn allocate(
        &self,
        layout: core::alloc::Layout,
    ) -> Result<core::ptr::NonNull<[u8]>, core::alloc::AllocError> {
        todo!()
    }

    unsafe fn deallocate(&self, ptr: core::ptr::NonNull<u8>, layout: core::alloc::Layout) {
        todo!()
    }
}
