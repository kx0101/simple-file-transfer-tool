use std::io::{self};
use std::io::{Read, Write};

pub fn send_message<W: Write>(writer: &mut W, msg_type: u32, payload: &[u8]) -> io::Result<()> {
    writer.write_all(&msg_type.to_be_bytes())?;

    let payload_len = payload.len() as u32;
    writer.write_all(&payload_len.to_be_bytes())?;

    writer.write_all(payload)?;
    writer.flush()?;

    Ok(())
}

pub fn recv_message<R: Read>(reader: &mut R) -> io::Result<(u32, Vec<u8>)> {
    let mut type_buf = [0u8; 4];
    reader.read_exact(&mut type_buf)?;
    let msg_type = u32::from_be_bytes(type_buf);

    let mut len_buf = [0u8; 4];
    reader.read_exact(&mut len_buf)?;
    let payload_len = u32::from_be_bytes(len_buf) as usize;

    let mut payload = vec![0u8; payload_len];
    reader.read_exact(&mut payload)?;

    Ok((msg_type, payload))
}
