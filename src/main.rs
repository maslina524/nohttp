#![no_std]
#![no_main]

use crate::os::error::ErrorCode;
use crate::os::windows::*;

mod os;

extern crate alloc;

#[global_allocator]
static ALLOCATOR: os::noalloc::WinAllocator = os::noalloc::WinAllocator;

#[cfg(not(test))]
mod panic_impl {
    use core::panic::PanicInfo;
    use crate::{os::windows::ExitProcess, eprintln};

    #[panic_handler]
    fn panic(info: &PanicInfo) -> ! {
        let msg = info.message().as_str().unwrap_or("No message for panic");
        eprintln!("panic: {msg}");

        if let Some(loc) = info.location() {
            let line = loc.line();
            let column = loc.column();
            let file_name = loc.file();
            eprintln!("{}:{}:{}", file_name, line, column);
        }
        unsafe { ExitProcess(101) }
    }
}

const AF_INET: i32 = 2;
const SOCK_STREAM: i32 = 1;
const IPPROTO_TCP: i32 = 6;
const INVALID_SOCKET: usize = usize::MAX;

const fn makeword(a: u8, b: u8) -> u16 {
    a as u16 | (b as u16) << 8
}

#[unsafe(no_mangle)]
extern "C" fn main() -> i32 {
    // Init Winsock
    let mut ws_data = WSADATA::default();
    let ret = unsafe { WSAStartup(
        makeword(2, 2), 
        &mut ws_data
    ) };

    if ret != 0 {
        ErrorCode::new(ret as u32).panic();
    }

    // Create Socket
    let socket = unsafe { socket(
        AF_INET, 
        SOCK_STREAM, 
        IPPROTO_TCP
    ) };
    if socket == INVALID_SOCKET {
        ErrorCode::new(ret as u32).panic();
    }

    println!("Hello World!");
    return 0;
}