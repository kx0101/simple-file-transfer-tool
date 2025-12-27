use crate::constants::{MSG_ERROR, MSG_FILE_CHUNK, MSG_FILE_COMPLETE, MSG_FILE_HEADER};
use crate::protocol::*;
use std::fs::File;
use std::io::{BufWriter, Read, Write};
use std::path::Path;
use std::{io, net::TcpListener, path::PathBuf};

pub fn run_server(port: u16, output: PathBuf) -> io::Result<()> {
    std::fs::create_dir_all(&output)?;

    let listener = TcpListener::bind(format!("0.0.0.0:{}", port))?;
    println!("Server listening on port {}", port);
    println!("Files will be saved to: {}", output.display());
    println!("Waiting for connections...\n");

    for (index, stream) in listener.incoming().enumerate() {
        match stream {
            Ok(stream) => {
                let addr = stream.peer_addr()?;
                println!("[Connection #{}] New client: {}", index + 1, addr);

                let mut reader = std::io::BufReader::new(stream.try_clone()?);
                let mut writer = std::io::BufWriter::new(stream);

                if let Err(e) = handle_client(&mut reader, &mut writer, &output) {
                    eprintln!("[Connection #{}] Error: {}", index + 1, e);
                } else {
                    println!("[Connection #{}] Transfer complete\n", index + 1);
                }
            }
            Err(e) => eprintln!("Connection failed: {}", e),
        }
    }

    Ok(())
}

fn handle_client<R: Read, W: Write>(
    reader: &mut R,
    writer: &mut W,
    output: &Path,
) -> io::Result<()> {
    let (msg_type, payload) = recv_message(reader)?;

    if msg_type != MSG_FILE_HEADER {
        let error_msg = format!("Expected FILE_HEADER, got {}", msg_type);
        send_message(writer, MSG_ERROR, error_msg.as_bytes())?;

        return Err(io::Error::new(io::ErrorKind::InvalidData, error_msg));
    }

    let filename_len = u32::from_be_bytes(payload[0..4].try_into().unwrap()) as usize;
    let filename = String::from_utf8_lossy(&payload[4..4 + filename_len]).to_string();
    let file_size = u64::from_be_bytes(
        payload[4 + filename_len..4 + filename_len + 8]
            .try_into()
            .unwrap(),
    );

    println!("Receiving: {} ({} bytes)", filename, file_size);

    let output_path = output.join(&filename);
    let file = File::create(&output_path)?;
    let mut file_writer = BufWriter::new(file);

    let mut total_received = 0u64;
    let mut last_progress = 0;

    loop {
        let (msg_type, payload) = recv_message(reader)?;

        match msg_type {
            MSG_FILE_CHUNK => {
                file_writer.write_all(&payload)?;
                total_received += payload.len() as u64;

                let progress = (total_received * 100 / file_size) as usize;
                if progress >= last_progress + 10 {
                    println!("   Progress: {}%", progress);
                    last_progress = progress;
                }
            }
            MSG_FILE_COMPLETE => {
                file_writer.flush()?;
                println!("Saved to: {}", output_path.display());
                break;
            }
            MSG_ERROR => {
                let error_msg = String::from_utf8_lossy(&payload);

                return Err(io::Error::new(io::ErrorKind::Other, error_msg.to_string()));
            }
            _ => {
                let error_msg = format!("Unexpected message type: {}", msg_type);
                send_message(writer, msg_type, error_msg.as_bytes())?;

                return Err(io::Error::new(io::ErrorKind::InvalidData, error_msg));
            }
        }
    }

    Ok(())
}
