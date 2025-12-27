use std::fs::File;
use std::io::{self, BufReader, Read};
use std::net::TcpStream;
use std::path::PathBuf;

use crate::constants::{CHUNK_SIZE, MSG_FILE_CHUNK, MSG_FILE_COMPLETE, MSG_FILE_HEADER};
use crate::protocol::send_message;

pub fn run_client(server: &str, file_path: PathBuf) -> io::Result<()> {
    println!("Connecting to {}...", server);
    let mut stream = TcpStream::connect(server)?;
    println!("Connected!");

    let file = File::open(&file_path)?;
    let metadata = file.metadata()?;
    let file_size = metadata.len();
    let filename = file_path
        .file_name()
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Invalid filename"))?
        .to_string_lossy()
        .to_string();

    println!("Sending: {} ({} bytes)", filename, file_size);

    let mut header = Vec::new();
    let filename_bytes = filename.as_bytes();
    header.extend_from_slice(&(filename_bytes.len() as u32).to_be_bytes());
    header.extend_from_slice(filename_bytes);
    header.extend_from_slice(&file_size.to_be_bytes());

    send_message(&mut stream, MSG_FILE_HEADER, &header)?;

    let mut reader = BufReader::new(file);
    let mut buffer = vec![0u8; CHUNK_SIZE];
    let mut total_sent = 0u64;
    let mut last_progress = 0;

    loop {
        let n = reader.read(&mut buffer)?;
        if n == 0 {
            break;
        }

        send_message(&mut stream, MSG_FILE_CHUNK, &buffer[..n])?;
        total_sent += n as u64;

        let progress = (total_sent * 100 / file_size) as usize;
        if progress >= last_progress + 10 {
            println!("   Progress: {}%", progress);
            last_progress = progress;
        }
    }

    send_message(&mut stream, MSG_FILE_COMPLETE, &[])?;

    println!("Transfer complete!");

    Ok(())
}
