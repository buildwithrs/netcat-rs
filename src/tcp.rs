use tokio::{
    io::{self, AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpSocket, TcpStream},
};

use crate::NCErrors;

pub async fn tcp_relay(stream: &mut TcpStream) -> Result<(), NCErrors> {
    let (mut reader, mut writer) = stream.split();
    let mut stdin = tokio::io::stdin();
    let mut stdout = tokio::io::stdout();

    let up = async {
        io::copy(&mut stdin, &mut writer).await?;
        writer.shutdown().await?;
        Ok::<(), io::Error>(())
    };

    let down = async {
        io::copy(&mut reader, &mut stdout).await?;
        stdout.flush().await?;
        Ok::<(), io::Error>(())
    };

    tokio::try_join!(up, down)?;
    Ok(())
}

pub async fn tcp_listen(ip: &str, port: u16) -> Result<(), NCErrors> {
    let listener = TcpListener::bind(format!("{}:{}", ip, port)).await?;
    let (mut stream, addr) = listener.accept().await?;
    println!("working on: {addr}");
    tcp_relay(&mut stream).await
}

pub async fn tcp_read(ip: &str, port: u16) -> Result<(), NCErrors> {
    let socket = TcpSocket::new_v4()?;
    let addr = format!("{}:{}", ip, port).parse().unwrap();
    let mut stream = socket.connect(addr).await?;
    tcp_relay(&mut stream).await
}
