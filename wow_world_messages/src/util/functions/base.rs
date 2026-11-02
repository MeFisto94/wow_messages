use crate::errors::{ParseErrorKind, MAX_ALLOCATION_SIZE_WRATH};
use std::io::Read;

/// Reads up to the terminator, however far that is. Quest and gossip texts run well past 256 bytes,
/// and stopping short leaves the rest to be read as the fields after it. The message is what bounds
/// the string.
pub fn read_c_string_to_vec<R: Read>(r: &mut R) -> Result<Vec<u8>, std::io::Error> {
    let mut v = Vec::new();

    let mut byte = read_u8_le(r)?;
    while byte != 0 {
        v.push(byte);
        byte = read_u8_le(r)?;
    }

    Ok(v)
}

pub fn read_sized_c_string_to_vec<R: Read>(
    r: &mut R,
    size: u32,
) -> Result<Vec<u8>, ParseErrorKind> {
    if u64::from(size) > MAX_ALLOCATION_SIZE_WRATH {
        return Err(ParseErrorKind::AllocationTooLargeError(size.into()));
    }

    let mut v = vec![0_u8; (size - 1) as usize];
    r.read_exact(&mut v)?;

    let _null_terminator = read_bool_u8(r)?;

    Ok(v)
}

pub fn read_bool_u8<R: Read>(r: &mut R) -> Result<bool, std::io::Error> {
    let v = read_u8_le(r)?;

    Ok(match v {
        0 => false,
        1 => true,
        v => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("invalid integer for bool: {v}"),
            ))
        }
    })
}

#[allow(unused)]
pub fn read_bool_u16<R: Read>(r: &mut R) -> Result<bool, std::io::Error> {
    let v = read_u16_le(r)?;

    Ok(match v {
        0 => false,
        1 => true,
        v => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("invalid integer for bool: {v}"),
            ))
        }
    })
}

pub fn read_bool_u32<R: Read>(r: &mut R) -> Result<bool, std::io::Error> {
    let v = read_u32_le(r)?;

    Ok(match v {
        0 => false,
        1 => true,
        v => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("invalid integer for bool: {v}"),
            ))
        }
    })
}

pub fn read_u8_le<R: Read>(r: &mut R) -> Result<u8, std::io::Error> {
    let mut v = [0_u8; 1];
    r.read_exact(&mut v)?;
    Ok(u8::from_le_bytes(v))
}

pub fn read_u16_le<R: Read>(r: &mut R) -> Result<u16, std::io::Error> {
    let mut v = [0_u8; 2];
    r.read_exact(&mut v)?;
    Ok(u16::from_le_bytes(v))
}

#[cfg(feature = "sync")]
pub fn read_u16_be<R: Read>(r: &mut R) -> Result<u16, std::io::Error> {
    let mut v = [0_u8; 2];
    r.read_exact(&mut v)?;
    Ok(u16::from_be_bytes(v))
}

pub fn read_u32_le<R: Read>(r: &mut R) -> Result<u32, std::io::Error> {
    let mut v = [0_u8; 4];
    r.read_exact(&mut v)?;
    Ok(u32::from_le_bytes(v))
}

pub fn read_u64_le<R: Read>(r: &mut R) -> Result<u64, std::io::Error> {
    let mut v = [0_u8; 8];
    r.read_exact(&mut v)?;
    Ok(u64::from_le_bytes(v))
}

pub fn read_i32_le<R: Read>(r: &mut R) -> Result<i32, std::io::Error> {
    let mut v = [0_u8; 4];
    r.read_exact(&mut v)?;
    Ok(i32::from_le_bytes(v))
}

pub fn read_f32_le<R: Read>(r: &mut R) -> Result<f32, std::io::Error> {
    let mut v = [0_u8; 4];
    r.read_exact(&mut v)?;
    Ok(f32::from_le_bytes(v))
}

pub const fn u16s_to_u32(high: u16, low: u16) -> u32 {
    (high as u32) << 16 | low as u32
}

pub const fn u32_to_u16s(a: u32) -> (u16, u16) {
    let low = a as u16;
    let high = ((a & (u16::MAX as u32) << 16) >> 16) as u16;

    (high, low)
}

#[cfg(test)]
mod test {
    use super::read_c_string_to_vec;

    #[test]
    fn a_long_string_is_read_to_its_terminator() {
        let mut bytes = vec![b'S'; 300];
        bytes.extend([0, 1]);
        let mut r = bytes.as_slice();
        assert_eq!(read_c_string_to_vec(&mut r).unwrap().len(), 300);
        assert_eq!(r, [1], "and what follows is left for the next field");
    }
}
