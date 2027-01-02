//! Bounds-checked reader for classic IWAD/PWAD archives.

use std::{error::Error, fmt, fs, path::Path};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WadError {
    TooShort,
    InvalidIdentification,
    InvalidDirectory,
    LumpOutOfBounds(usize),
    Io(String),
}

impl fmt::Display for WadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooShort => write!(f, "WAD is shorter than its 12-byte header"),
            Self::InvalidIdentification => write!(f, "WAD identifier must be IWAD or PWAD"),
            Self::InvalidDirectory => write!(f, "WAD directory is invalid or out of bounds"),
            Self::LumpOutOfBounds(i) => write!(f, "lump {i} is out of bounds"),
            Self::Io(message) => write!(f, "WAD I/O error: {message}"),
        }
    }
}

impl Error for WadError {}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lump {
    pub name: [u8; 8],
    offset: usize,
    size: usize,
}

impl Lump {
    pub fn name_string(&self) -> String {
        let end = self.name.iter().position(|&b| b == 0).unwrap_or(8);
        String::from_utf8_lossy(&self.name[..end]).into_owned()
    }
}

#[derive(Debug, Clone)]
pub struct Wad {
    bytes: Vec<u8>,
    pub identifier: [u8; 4],
    pub lumps: Vec<Lump>,
}

impl Wad {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, WadError> {
        let bytes = fs::read(path).map_err(|e| WadError::Io(e.to_string()))?;
        Self::parse(bytes)
    }

    pub fn parse(bytes: Vec<u8>) -> Result<Self, WadError> {
        if bytes.len() < 12 {
            return Err(WadError::TooShort);
        }

        let identifier: [u8; 4] = bytes[0..4].try_into().unwrap();
        if identifier != *b"IWAD" && identifier != *b"PWAD" {
            return Err(WadError::InvalidIdentification);
        }

        let count = read_u32(&bytes, 4)? as usize;
        let directory = read_u32(&bytes, 8)? as usize;
        let directory_bytes = count.checked_mul(16).ok_or(WadError::InvalidDirectory)?;
        let directory_end = directory.checked_add(directory_bytes).ok_or(WadError::InvalidDirectory)?;
        if directory < 12 || directory_end > bytes.len() {
            return Err(WadError::InvalidDirectory);
        }

        let mut lumps = Vec::with_capacity(count);
        for index in 0..count {
            let at = directory + index * 16;
            let offset = read_u32(&bytes, at)? as usize;
            let size = read_u32(&bytes, at + 4)? as usize;
            let end = offset.checked_add(size).ok_or(WadError::InvalidDirectory)?;
            if end > bytes.len() {
                return Err(WadError::InvalidDirectory);
            }
            let mut name = [0; 8];
            name.copy_from_slice(&bytes[at + 8..at + 16]);
            lumps.push(Lump { name, offset, size });
        }

        Ok(Self { bytes, identifier, lumps })
    }

    /// Search backwards: later PWAD entries override earlier entries.
    pub fn check_num_for_name(&self, name: &str) -> Option<usize> {
        let wanted = canonical_name(name)?;
        self.lumps.iter().rposition(|lump| canonical_lump_name(&lump.name) == wanted)
    }

    pub fn lump(&self, index: usize) -> Result<&[u8], WadError> {
        let entry = self.lumps.get(index).ok_or(WadError::LumpOutOfBounds(index))?;
        Ok(&self.bytes[entry.offset..entry.offset + entry.size])
    }

    pub fn lump_by_name(&self, name: &str) -> Option<&[u8]> {
        self.check_num_for_name(name).and_then(|index| self.lump(index).ok())
    }
}

fn read_u32(bytes: &[u8], at: usize) -> Result<u32, WadError> {
    let slice = bytes.get(at..at + 4).ok_or(WadError::InvalidDirectory)?;
    Ok(u32::from_le_bytes(slice.try_into().unwrap()))
}

fn canonical_name(name: &str) -> Option<[u8; 8]> {
    if name.is_empty() || name.len() > 8 || !name.is_ascii() {
        return None;
    }
    let mut result = [0; 8];
    for (out, byte) in result.iter_mut().zip(name.bytes()) {
        *out = byte.to_ascii_uppercase();
    }
    Some(result)
}

fn canonical_lump_name(name: &[u8; 8]) -> [u8; 8] {
    let mut result = *name;
    for byte in &mut result {
        *byte = byte.to_ascii_uppercase();
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tiny_wad() -> Vec<u8> {
        let mut bytes = vec![0u8; 12 + 3 + 16];
        bytes[0..4].copy_from_slice(b"IWAD");
        bytes[4..8].copy_from_slice(&1u32.to_le_bytes());
        bytes[8..12].copy_from_slice(&15u32.to_le_bytes());
        bytes[12..15].copy_from_slice(b"abc");
        bytes[15..19].copy_from_slice(&12u32.to_le_bytes());
        bytes[19..23].copy_from_slice(&3u32.to_le_bytes());
        bytes[23..31].copy_from_slice(b"TESTLUMP");
        bytes
    }

    #[test]
    fn parses_and_reads_lump() {
        let wad = Wad::parse(tiny_wad()).unwrap();
        assert_eq!(wad.identifier, *b"IWAD");
        assert_eq!(wad.lump(0).unwrap(), b"abc");
        assert_eq!(wad.check_num_for_name("testlump"), Some(0));
    }

    #[test]
    fn rejects_bad_identification() {
        let mut bytes = tiny_wad();
        bytes[0..4].copy_from_slice(b"NOPE");
        assert_eq!(Wad::parse(bytes).unwrap_err(), WadError::InvalidIdentification);
    }

    #[test]
    fn later_duplicate_lump_wins() {
        let mut bytes = vec![0u8; 12 + 2 + 32];
        bytes[0..4].copy_from_slice(b"PWAD");
        bytes[4..8].copy_from_slice(&2u32.to_le_bytes());
        bytes[8..12].copy_from_slice(&14u32.to_le_bytes());
        bytes[12..14].copy_from_slice(b"xy");
        for (i, offset) in [12u32, 13u32].iter().enumerate() {
            let at = 14 + i * 16;
            bytes[at..at + 4].copy_from_slice(&offset.to_le_bytes());
            bytes[at + 4..at + 8].copy_from_slice(&1u32.to_le_bytes());
            bytes[at + 8..at + 16].copy_from_slice(b"PATCH01\0");
        }
        let wad = Wad::parse(bytes).unwrap();
        assert_eq!(wad.check_num_for_name("patch01"), Some(1));
        assert_eq!(wad.lump_by_name("PATCH01"), Some(&b"y"[..]));
    }
}
