#![no_std]
#![no_main]

use core::mem;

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
const INADDR_ANY: u32 = 0x00000000;
const SOCKET_ERROR: i32 = -1;
const SOMAXCONN: i32 = 0x7FFFFFFF;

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
    let server_socket = unsafe { socket(
        AF_INET, 
        SOCK_STREAM, 
        IPPROTO_TCP
    ) };
    if server_socket == INVALID_SOCKET {
        ErrorCode::new(ret as u32).panic();
    }

    // Bind
    let server_addr = SOCKADDR_IN {
        sin_family: AF_INET as u16,
        sin_port: unsafe { htons(8080) },
        sin_addr: IN_ADDR {
            S_un: IN_ADDR_UNION {
                S_addr: INADDR_ANY
            }
        },
        sin_zero: unsafe { mem::zeroed() }
    };

    let ret = unsafe { bind(
        server_socket, 
        &server_addr as *const _ as *const SOCKADDR, 
        size_of::<SOCKADDR_IN>() as i32
    ) };
    if ret == SOCKET_ERROR {
        ErrorCode::lastws().panic()
    }

    // Listen
    let ret = unsafe { listen(
        server_socket,
        SOMAXCONN
    ) };
    if ret == SOCKET_ERROR {
        ErrorCode::lastws().panic()
    }

    // Accept Messages
    let mut client_addr: SOCKADDR_IN = unsafe { mem::zeroed() };
    let mut len_client_addr = size_of::<SOCKADDR_IN>() as i32;
    let client_socket = unsafe { accept(
        server_socket, 
        &mut client_addr as *mut _ as *mut SOCKADDR,  
        &mut len_client_addr as *mut i32
    ) };
    if client_socket == INVALID_SOCKET {
        ErrorCode::lastws().panic()
    }

    // loop ...

    // Close Sockets
    unsafe { closesocket(client_socket) };
    unsafe { closesocket(server_socket) };
    unsafe { WSACleanup() };

    println!("Hello World!");
    return 0;
}