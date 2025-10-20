use lazy_static::lazy_static;
use core::{alloc::{GlobalAlloc,Layout,},cmp::max};


lazy_static!(
    pub static ref PAGE_SIZE:usize  = unsafe {
        libc::vm_page_size
    };
);


pub struct PageAloc {}


unsafe impl GlobalAlloc for PageAloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {

        let align_layout = match layout.align_to(max(layout.align(),*PAGE_SIZE)) {
            Ok(l) => l.pad_to_align(),
            Err(_) => return core::ptr::null_mut()
        };
        
        let addr = unsafe {
            libc::mmap(
                core::ptr::null_mut(), 
                align_layout.size(), 
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_PRIVATE | libc::MAP_ANONYMOUS, 
                -1, 
                0
            )
        };

        addr as _

    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        if let Ok(align_layout)  = layout.align_to(max(layout.align(),*PAGE_SIZE))      {
            unsafe {libc::munmap(ptr as _,align_layout.pad_to_align().size());}
        }  
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        
    }
}


