use std::io;
pub fn frame(opcode: u8, data: &[u8], mask: &[u8]) -> io::Result<Vec<u8>> {
    let n = data.len();
    if mask.len() != 4 || n > u32::MAX as usize - 14 {
        return Err(io::Error::other(
            "ERR_OUT_OF_RANGE: Invalid WebSocket frame size",
        ));
    }
    let mut out = Vec::with_capacity(n + 14);
    out.push(opcode | 128);
    match n {
        0..=125 => out.push(128 | n as u8),
        126..=65535 => {
            out.push(254);
            out.extend_from_slice(&(n as u16).to_be_bytes());
        }
        _ => {
            out.push(255);
            out.extend_from_slice(&(n as u64).to_be_bytes());
        }
    }
    out.extend_from_slice(mask);
    out.extend(data.iter().enumerate().map(|(i, b)| b ^ mask[i & 3]));
    Ok(out)
}
