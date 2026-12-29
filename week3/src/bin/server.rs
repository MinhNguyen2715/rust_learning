use std::ptr;
use std::thread;

use windows::{Win32::Networking::WinSock::*, core::PCSTR};
use week3::*;
use week3::errors::NetworkError;
fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}
fn run() -> Result<(), NetworkError> {
    let mut wsa_data = WSADATA::default();
    // Init Winsock
    let i_result = unsafe{WSAStartup(0x0202, &mut wsa_data)};
    if i_result != 0 {
        return Err(NetworkError::WsaStartup(i_result));
    }
    let _wsa = WsaGuard;
    let addrinfo = ADDRINFOA{
        ai_family: i32::from(AF_INET.0),
        ai_socktype: SOCK_STREAM.0,
        ai_protocol: IPPROTO_TCP.0,
        ai_flags: AI_PASSIVE as i32,
        ..ADDRINFOA::default()
    };

    // Server address + port
    let mut result: *mut ADDRINFOA = ptr::null_mut();
    let i_result = unsafe {
        getaddrinfo(
            PCSTR::null(),
            DEFAULT_PORT, 
            Some(&addrinfo), 
            &mut result)
    };

    if i_result != 0 {
        return Err(NetworkError::GetAddrInfo(i_result));
    }

    let _addr_guard = AddrInfoGuard(result);
    
    let ptr = result;
    let info = unsafe { &*ptr };

    // Socket to listen for client
    let listen_socket = unsafe {
        socket(info.ai_family, WINSOCK_SOCKET_TYPE(info.ai_socktype), info.ai_protocol)
    };

    // let Ok(listen_socket) = listen_socket else {
    //     let err = unsafe { WSAGetLastError().0 };
    //     eprintln!("socket failed with error: {err}");
    //     unsafe {
    //         freeaddrinfo(Some(result));
    //         WSACleanup();
    //     }
    //     return;

    // };

    let Ok(listen_socket) = listen_socket else {
        return Err(NetworkError::Socket(unsafe { WSAGetLastError().0 }));
    };

    let _sock = SocketGuard(listen_socket);

    // TCP listen socket
    let i_result = unsafe {
        bind(listen_socket, info.ai_addr, info.ai_addrlen as i32)
    };

    if i_result == SOCKET_ERROR{
        let err = unsafe {WSAGetLastError().0};
        return Err(NetworkError::Bind(err));
    };

    drop(_addr_guard);

    let i_result = unsafe { listen(listen_socket, SOMAXCONN as i32)};

    if i_result == SOCKET_ERROR{
        return Err(NetworkError::Listen(unsafe { WSAGetLastError().0 }));
    };

    loop {
        // Accept
        let client_socket = unsafe { accept(listen_socket, None, None) };

        let Ok(client_socket) = client_socket else {
            let err = unsafe { WSAGetLastError().0 };
            eprintln!("accept failed with error: {err}");
            continue;
        };

        let sock = client_socket.0;

        thread::spawn(move || {
            if let Err(e) = client(SOCKET(sock)) {
                eprintln!("Client error: {e}");
            }
        });
    }


}

fn client(client_socket: SOCKET) -> Result<(), NetworkError>{
    let _sock = SocketGuard(client_socket);
    let mut recvbuf = [0u8; DEFAULT_BUFLEN];

    loop{
        let i_result =  unsafe {
            recv(client_socket, &mut recvbuf, SEND_RECV_FLAGS(0))
        };

        if i_result > 0 {
            println!("Bytes received: {}", i_result);

            let i_send_result = unsafe { 
                send(
                    client_socket,
                    &recvbuf[..i_result as usize],
                    SEND_RECV_FLAGS(0))
            };

            if i_send_result == SOCKET_ERROR{
                return Err(NetworkError::Send(unsafe{WSAGetLastError().0}));
            };
            println!("Bytes sent: {}", i_send_result);
        }

        else if i_result == 0 {
            println!("Connection closing...");
            break;
        }

        else{
            return Err(NetworkError::Recv(unsafe{WSAGetLastError().0}));
        }
    }

    let i_result = unsafe {
        shutdown(client_socket, SD_SEND)
    };
    if i_result == SOCKET_ERROR{
        return Err(NetworkError::Shutdown(unsafe{WSAGetLastError().0}));
    };
    
    Ok(())
}
