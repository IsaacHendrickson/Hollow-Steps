//! Pitched copies of a WAV. Macroquad cannot change a sound's pitch, but its backend
//! (quad-snd) resamples every file to 44.1 kHz, so a file that claims another sample rate
//! plays higher and faster, or lower and slower.

/// A copy of a 16-bit PCM WAV that plays `factor` times as high (and as fast), made by
/// scaling the sample rate in its `fmt ` chunk, with the byte rate to match. `None` for
/// anything else, including a file cut off before the end of that chunk.
pub fn repitch_wav(bytes: &[u8], factor: f32) -> Option<Vec<u8>> {
    if !factor.is_finite() || factor <= 0.0 {
        return None;
    }
    if bytes.get(..4)? != b"RIFF" || bytes.get(8..12)? != b"WAVE" {
        return None;
    }
    let body = find_chunk(bytes, b"fmt ")?;
    let fmt = bytes.get(body..body.checked_add(16)?)?;
    let u16_at = |at: usize| u16::from_le_bytes([fmt[at], fmt[at + 1]]);
    let (format, block_align, bits) = (u16_at(0), u16_at(12), u16_at(14));
    let rate = u32::from_le_bytes([fmt[4], fmt[5], fmt[6], fmt[7]]);
    if format != 1 || bits != 16 || block_align == 0 {
        return None;
    }
    let new_rate = (f64::from(rate) * f64::from(factor)).round();
    if !(1.0..=f64::from(u32::MAX)).contains(&new_rate) {
        return None;
    }
    let new_rate = new_rate as u32;
    // The backend's WAV reader refuses a byte rate that is not exactly this.
    let byte_rate = new_rate.checked_mul(u32::from(block_align))?;
    let mut copy = bytes.to_vec();
    copy[body + 4..body + 8].copy_from_slice(&new_rate.to_le_bytes());
    copy[body + 8..body + 12].copy_from_slice(&byte_rate.to_le_bytes());
    Some(copy)
}

/// Where the contents of the first chunk called `id` start, walking the chunks after the
/// 12-byte RIFF header. `None` when there is none, or the file ends first.
fn find_chunk(bytes: &[u8], id: &[u8; 4]) -> Option<usize> {
    let mut start = 12_usize;
    loop {
        let body = start.checked_add(8)?;
        let header = bytes.get(start..body)?;
        let size = u32::from_le_bytes([header[4], header[5], header[6], header[7]]) as usize;
        if &header[..4] == id {
            return (size >= 16 && bytes.len() - body >= size).then_some(body);
        }
        // A chunk of odd size is followed by one byte of padding.
        start = body.checked_add(size)?.checked_add(size & 1)?;
    }
}
