//! Lets Rio be a single file. Microsoft's small WebView2 loader is normally a DLL that must sit
//! next to the program. Here it travels inside the program and is loaded when first needed.

#![allow(non_snake_case, non_upper_case_globals)]

use std::ffi::{c_char, c_void, CStr};
use std::os::windows::ffi::OsStrExt;
use std::sync::OnceLock;

const LOADER: &[u8] = include_bytes!("../assets/windows/WebView2Loader.dll");
const FAILED: i32 = 0x8007_007Eu32 as i32; // the "module not found" HRESULT

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryW(name: *const u16) -> *mut c_void;
    fn GetProcAddress(module: *mut c_void, name: *const c_char) -> *mut c_void;
}

fn module() -> Option<usize> {
    static MODULE: OnceLock<Option<usize>> = OnceLock::new();
    *MODULE.get_or_init(|| {
        let path = crate::home::folder().ok()?.join("WebView2Loader.dll");
        // Never load a file that isn't exactly the one that came with Rio.
        if std::fs::read(&path).ok().as_deref() != Some(LOADER) {
            std::fs::write(&path, LOADER).ok()?;
        }
        let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
        // SAFETY: `wide` is a full path that ends in zero and outlives the call.
        let module = unsafe { LoadLibraryW(wide.as_ptr()) };
        (!module.is_null()).then_some(module as usize)
    })
}

fn function(name: &CStr) -> Option<*mut c_void> {
    // SAFETY: the module is never unloaded and the name ends in zero.
    let found = unsafe { GetProcAddress(module()? as *mut c_void, name.as_ptr()) };
    (!found.is_null()).then_some(found)
}

type P = *const c_void;
type Create = unsafe extern "system" fn(P, P, P, P) -> i32;
type Version = unsafe extern "system" fn(P, P) -> i32;
type Compare = unsafe extern "system" fn(P, P, P) -> i32;

#[no_mangle]
unsafe extern "system" fn CreateCoreWebView2EnvironmentWithOptions(a: P, b: P, c: P, d: P) -> i32 {
    match function(c"CreateCoreWebView2EnvironmentWithOptions") {
        // SAFETY: this is the documented signature, and the arguments are passed on untouched.
        Some(f) => std::mem::transmute::<*mut c_void, Create>(f)(a, b, c, d),
        None => FAILED,
    }
}
#[no_mangle]
unsafe extern "system" fn GetAvailableCoreWebView2BrowserVersionString(a: P, b: P) -> i32 {
    match function(c"GetAvailableCoreWebView2BrowserVersionString") {
        // SAFETY: as above.
        Some(f) => std::mem::transmute::<*mut c_void, Version>(f)(a, b),
        None => FAILED,
    }
}
#[no_mangle]
unsafe extern "system" fn CompareBrowserVersions(a: P, b: P, c: P) -> i32 {
    match function(c"CompareBrowserVersions") {
        // SAFETY: as above.
        Some(f) => std::mem::transmute::<*mut c_void, Compare>(f)(a, b, c),
        None => FAILED,
    }
}

// The linker looks for each function by two names. Finding both here, it leaves the DLL out.
#[no_mangle]
#[used]
static __imp_CreateCoreWebView2EnvironmentWithOptions: Create = CreateCoreWebView2EnvironmentWithOptions;
#[no_mangle]
#[used]
static __imp_GetAvailableCoreWebView2BrowserVersionString: Version = GetAvailableCoreWebView2BrowserVersionString;
#[no_mangle]
#[used]
static __imp_CompareBrowserVersions: Compare = CompareBrowserVersions;
