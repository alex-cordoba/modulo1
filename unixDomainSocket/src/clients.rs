use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::time::Instant;

const DEFAULT_SOCKET_PATH: &str = "/tmp/latencia_uds.sock";
const STIMULUS: &[u8] = b"ping";
const EXPECTED_RESPONSE: &[u8] = b"pong";

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let socket_path = args
        .get(1)
        .cloned()
        .unwrap_or_else(|| DEFAULT_SOCKET_PATH.to_string());

    let mut stream = UnixStream::connect(&socket_path)?;
    let mut response_buf = [0_u8; 4];

    println!("Conectado a: {socket_path}");
    println!("Estímulo: ping");

    let start = Instant::now();
    stream.write_all(STIMULUS)?;
    stream.read_exact(&mut response_buf)?;
    let latency = start.elapsed();

    let response = String::from_utf8_lossy(&response_buf);
    if response_buf.as_slice() != EXPECTED_RESPONSE {
        eprintln!("Respuesta inesperada: {response}");
        return Ok(());
    }

    println!("Respuesta recibida: {response}");
    println!("Latencia end-to-end: {:.6} ms", latency.as_secs_f64() * 1_000.0);

    Ok(())
}
