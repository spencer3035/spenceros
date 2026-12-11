pub use buddy::BUDDY_ALLOCATOR;

pub type KernelAllocator = buddy::PhysicalMemoryAllocator;
pub mod buddy;

pub mod simple;
