use std::fs;
use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::thread;

const DEFAULT_SOCKET_PATH: &str = "/tmp/latencia_uds.sock";
const STIMULUS: &[u8] = b"ping";
const RESPONSE: &[u8] = b"pong";

fn handle_client(mut stream: UnixStream) -> std::io::Result<()> {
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
    let socket_path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| DEFAULT_SOCKET_PATH.to_string());

    if Path::new(&socket_path).exists() {
        fs::remove_file(&socket_path)?;
    }

    let listener = UnixListener::bind(&socket_path)?;
    println!("Servidor UDS escuchando en: {socket_path}");

    for stream in listener.incoming() {
        match stream {
            Ok(stream) => {
                thread::spawn(move || {
                    if let Err(err) = handle_client(stream) {
                        eprintln!("Error en conexión UDS: {err}");
                    }
                });
            }
            Err(err) => eprintln!("Error aceptando conexión UDS: {err}"),
        }
    }

    Ok(())
}
