use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

const DEFAULT_ADDR: &str = "127.0.0.1:9001";
const STIMULUS: &[u8] = b"ping";
const RESPONSE: &[u8] = b"pong";

fn handle_client(mut stream: TcpStream) -> std::io::Result<()> {
    stream.set_nodelay(true)?;
    let mut buf = [0_u8; 64];

    loop {
        let bytes_read = stream.read(&mut buf)?;
        if bytes_read == 0 {
            break;
        }
        if &buf[..bytes_read] == STIMULUS {
            stream.write_all(RESPONSE)?;
        }
    }

    Ok(())
}

fn main() -> std::io::Result<()> {
    let addr = std::env::args()
        .nth(1)
        .unwrap_or_else(|| DEFAULT_ADDR.to_string());
    let listener = TcpListener::bind(&addr)?;

    println!("Servidor TCP loopback escuchando en: {addr}");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                thread::spawn(move || {
                    if let Err(err) = handle_client(stream) {
                        eprintln!("Error en conexión TCP: {err}");
                    }
                });
            }
            Err(err) => eprintln!("Error aceptando conexión TCP: {err}"),
        }
    }

    Ok(())
}
