use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Instant;

const DEFAULT_ADDR: &str = "127.0.0.1:9001";
const STIMULUS: &[u8] = b"ping";
const EXPECTED_RESPONSE: &[u8] = b"pong";

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().collect();
    let addr = args
        .get(1)
        .cloned()
        .unwrap_or_else(|| DEFAULT_ADDR.to_string());

    let mut stream = TcpStream::connect(&addr)?;
    stream.set_nodelay(true)?;
    let mut response_buf = [0_u8; 4];

    println!("Conectado a: {addr}");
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
