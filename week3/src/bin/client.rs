use std::{io::{self, Write}, ptr};

use windows::Win32::Networking::WinSock::*;
use week3::*;
use week3::errors::NetworkError;

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), NetworkError>{
    let mut wsa_data = WSADATA::default();
    // init Winsock 
    let i_result = unsafe{WSAStartup(0x0202, &mut wsa_data)};
    if i_result != 0 {
        return Err(NetworkError::WsaStartup(i_result));
    }

    // Auto cleanup
    let _wsa = WsaGuard;

    let addrinfo = ADDRINFOA{
        ai_family: i32::from(AF_UNSPEC.0),
        ai_socktype: SOCK_STREAM.0,
        ai_protocol: IPPROTO_TCP.0,
        ..ADDRINFOA::default()
    };    
    
    // Server address + port
    let mut result: *mut ADDRINFOA = ptr::null_mut();
    let i_result = unsafe {
        getaddrinfo(
            DEFAULT_HOST, 
            DEFAULT_PORT, 
            Some(&addrinfo), 
            &mut result)
    };

    if i_result != 0 {
        return Err(NetworkError::GetAddrInfo(i_result));
    }

    let _addr_guard = AddrInfoGuard(result);

    let mut connect_socket = INVALID_SOCKET;
    let mut ptr = result;
    while !ptr.is_null() {
        let info = unsafe { &*ptr };
        // Create socket
        let sock = unsafe {
            socket(
                info.ai_family,
                WINSOCK_SOCKET_TYPE(info.ai_socktype),
                info.ai_protocol
            )
        };

        let Ok(sock) = sock else{
            ptr = info.ai_next;
            continue;
        };

        // Connect to server
        if unsafe { connect( sock,
                            info.ai_addr,
                            info.ai_addrlen as i32 ) }
                            == SOCKET_ERROR {
            unsafe {closesocket(sock)};
            ptr = info.ai_next;
            continue;
        }

        connect_socket = sock;
        break;
    }

    if connect_socket == INVALID_SOCKET {
        return Err(NetworkError::ConnectFailed);
    }

    // release socket before return
    let sock = SocketGuard(connect_socket);

    let mut input = String::new();
    let mut recvbuf = [0u8; DEFAULT_BUFLEN];
    let mut server_closed = false;

    loop {
        print!("Client: ");
        io::stdout().flush()?;

        input.clear();
        if io::stdin().read_line(&mut input)? == 0{
            break;
        }

        let msg = input.trim();
        if msg.is_empty() {
            continue;
        }
        if msg.eq_ignore_ascii_case("exit") {
            break;
        }
        
        // Send
        if unsafe {send(sock.0, msg.as_bytes(), SEND_RECV_FLAGS(0)) } == SOCKET_ERROR {
            return Err(NetworkError::Send( unsafe{ WSAGetLastError().0 }));
        }

        // Receive 
        let n = unsafe { recv(sock.0, &mut recvbuf, SEND_RECV_FLAGS(0)) };
        if n > 0 {
            let reply = String::from_utf8_lossy(&recvbuf[..n as usize]);
            println!("Server: {reply}");
        } else if n == 0 {
            println!("Connection closed by server.");
            server_closed = true;
            break;
        } else {
            return Err(NetworkError::Recv(unsafe { WSAGetLastError().0 }));
        }
        
    }

    // Close 
    if !server_closed {
        if unsafe { shutdown(sock.0, SD_SEND) } == SOCKET_ERROR {
            return Err(NetworkError::Shutdown(unsafe { WSAGetLastError().0 }));
        }
    }

    Ok(())
    
}

