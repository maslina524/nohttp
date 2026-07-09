use core::fmt::Display;

use alloc::string::String;

use crate::os::windows::*;
use crate::target_os;

const FORMAT_MESSAGE_FROM_SYSTEM: u32 = 0x00001000;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ErrorCode(u32);

impl ErrorCode {
    pub fn new(code: u32) -> Self {
        Self(code)
    }

    pub fn last() -> Self {
        let code = unsafe { GetLastError() };
        Self::new(code)
    }

    pub fn lastws() -> Self {
        let code = unsafe { WSAGetLastError() };
        Self::new(code as u32)
    }

    pub fn code(&self) -> u32 {
        self.0
    }

    #[track_caller]
    pub fn panic(&self) -> ! {
        panic!("Api {} err: {}", target_os!(), self)
    }
}

impl Display for ErrorCode {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let buf = [0u16; 128];
        let len = unsafe { FormatMessageW(
            FORMAT_MESSAGE_FROM_SYSTEM, 
            core::ptr::null(), 
            self.0, 
            0, 
            buf.as_ptr() as *mut u16, 
            128, 
            core::ptr::null()
        ) };

        let slice = unsafe { core::slice::from_raw_parts(&buf as *const u16, len as usize) };
        let string = String::from_utf16_lossy(slice);

        write!(f, "{string}")
    }
}

impl core::error::Error for ErrorCode {}