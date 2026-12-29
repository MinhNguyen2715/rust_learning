use windows::core::{PCSTR, s};
use windows::Win32::Networking::WinSock::{SOCKET, WSACleanup, closesocket, ADDRINFOA, freeaddrinfo};
pub mod errors;

pub const DEFAULT_BUFLEN: usize = 512;
pub const DEFAULT_PORT: PCSTR = s!("27015");
pub const DEFAULT_HOST: PCSTR = s!("127.0.0.1");

pub struct WsaGuard;
impl Drop for WsaGuard {
    fn drop(&mut self) {
        unsafe { WSACleanup() };
    }
}

pub struct SocketGuard(pub SOCKET);
impl Drop for SocketGuard {
    fn drop(&mut self) {
        unsafe { closesocket(self.0) };
    }
}

pub struct AddrInfoGuard(pub *mut ADDRINFOA);
impl Drop for AddrInfoGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { freeaddrinfo(Some(self.0)) };
        }
    }
}