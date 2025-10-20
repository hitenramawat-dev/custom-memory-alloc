use lazy_static::lazy_static;
use core::alloc::{GlobalAlloc,Layout};


lazy_static!(
    pub static ref PAGE_SIZE:usize  = unsafe {
        libc::vm_page_size
    };
);


pub struct PageAloc {}


unsafe impl GlobalAlloc for PageAloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        
    }
    
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        
    }
}


