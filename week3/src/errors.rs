// src/errors.rs
use thiserror::Error;

#[derive(Error, Debug)]
pub enum NetworkError {
    #[error("WSAStartup failed with error code: {0}")]
    WsaStartup(i32),

    #[error("getaddrinfo failed with error code: {0}")]
    GetAddrInfo(i32),

    #[error("socket creation failed with error code: {0}")]
    Socket(i32),

    #[error("connect failed: unable to connect to server")]
    ConnectFailed,

    #[error("bind failed with error code: {0}")]
    Bind(i32),

    #[error("listen failed with error code: {0}")]
    Listen(i32),

    #[error("accept failed with error code: {0}")]
    Accept(i32),

    #[error("send failed with error code: {0}")]
    Send(i32),

    #[error("recv failed with error code: {0}")]
    Recv(i32),

    #[error("shutdown failed with error code: {0}")]
    Shutdown(i32),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
}