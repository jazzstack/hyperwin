// MSVC-ABI operator new/delete and std::nothrow for the statically-linked
// WebView2 loader. LLVM emits these `??`-mangled COFF symbols fine; the mingw
// assembler and GNU ld cannot, which is why they are Rust rather than C.

extern "C" {
    fn malloc(size: usize) -> *mut u8;
    fn free(ptr: *mut u8);
}

#[repr(C)]
pub struct NotHrowT {
    _byte: u8,
}

#[used]
#[export_name = "?nothrow@std@@3Unothrow_t@1@B"]
static STD_NOTHROW: NotHrowT = NotHrowT { _byte: 0 };

#[export_name = "??2@YAPEAX_KAEBUnothrow_t@std@@@Z"]
pub unsafe extern "C" fn op_new_nothrow(sz: usize, _nthr: *const NotHrowT) -> *mut u8 {
    malloc(sz)
}

#[export_name = "??2@YAPEAX_K@Z"]
pub unsafe extern "C" fn op_new(sz: usize) -> *mut u8 {
    malloc(sz)
}

#[export_name = "??_U@YAPEAX_KAEBUnothrow_t@std@@@Z"]
pub unsafe extern "C" fn op_new_arr_nothrow(sz: usize, _nthr: *const NotHrowT) -> *mut u8 {
    malloc(sz)
}

#[export_name = "??_U@YAPEAX_K@Z"]
pub unsafe extern "C" fn op_new_arr(sz: usize) -> *mut u8 {
    malloc(sz)
}

#[export_name = "??3@YAXPEAXAEBUnothrow_t@std@@@Z"]
pub unsafe extern "C" fn op_delete_nothrow(p: *mut u8, _nthr: *const NotHrowT) {
    free(p)
}

#[export_name = "??3@YAXPEAX_K@Z"]
pub unsafe extern "C" fn op_delete_sz(p: *mut u8, _sz: usize) {
    free(p)
}

#[export_name = "??3@YAXPEAX@Z"]
pub unsafe extern "C" fn op_delete(p: *mut u8) {
    free(p)
}

#[export_name = "??_V@YAXPEAXAEBUnothrow_t@std@@@Z"]
pub unsafe extern "C" fn op_delete_arr_nothrow(p: *mut u8, _nthr: *const NotHrowT) {
    free(p)
}

#[export_name = "??_V@YAXPEAX_K@Z"]
pub unsafe extern "C" fn op_delete_arr_sz(p: *mut u8, _sz: usize) {
    free(p)
}

#[export_name = "??_V@YAXPEAX@Z"]
pub unsafe extern "C" fn op_delete_arr(p: *mut u8) {
    free(p)
}
