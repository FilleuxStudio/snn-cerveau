//! Format binaire maison, sans dépendance.

use std::io::{self, Read, Write};

pub struct Ecrivain<W: Write>(pub W);

impl<W: Write> Ecrivain<W> {
    pub fn u32(&mut self, x: u32) -> io::Result<()> {
        self.0.write_all(&x.to_le_bytes())
    }
    pub fn u64(&mut self, x: u64) -> io::Result<()> {
        self.0.write_all(&x.to_le_bytes())
    }
    pub fn f32(&mut self, x: f32) -> io::Result<()> {
        self.0.write_all(&x.to_le_bytes())
    }
    pub fn texte(&mut self, s: &str) -> io::Result<()> {
        self.u32(s.len() as u32)?;
        self.0.write_all(s.as_bytes())
    }
    pub fn f32s(&mut self, v: &[f32]) -> io::Result<()> {
        self.u32(v.len() as u32)?;
        for &x in v {
            self.f32(x)?;
        }
        Ok(())
    }
    pub fn u32s(&mut self, v: &[u32]) -> io::Result<()> {
        self.u32(v.len() as u32)?;
        for &x in v {
            self.u32(x)?;
        }
        Ok(())
    }
}

pub struct Lecteur<R: Read>(pub R);

impl<R: Read> Lecteur<R> {
    fn octets<const K: usize>(&mut self) -> io::Result<[u8; K]> {
        let mut b = [0u8; K];
        self.0.read_exact(&mut b)?;
        Ok(b)
    }
    pub fn u32(&mut self) -> io::Result<u32> {
        Ok(u32::from_le_bytes(self.octets()?))
    }
    pub fn u64(&mut self) -> io::Result<u64> {
        Ok(u64::from_le_bytes(self.octets()?))
    }
    pub fn f32(&mut self) -> io::Result<f32> {
        Ok(f32::from_le_bytes(self.octets()?))
    }
    pub fn texte(&mut self) -> io::Result<String> {
        let n = self.u32()? as usize;
        let mut b = vec![0u8; n];
        self.0.read_exact(&mut b)?;
        String::from_utf8(b).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }
    pub fn f32s(&mut self) -> io::Result<Vec<f32>> {
        let n = self.u32()? as usize;
        (0..n).map(|_| self.f32()).collect()
    }
    pub fn u32s(&mut self) -> io::Result<Vec<u32>> {
        let n = self.u32()? as usize;
        (0..n).map(|_| self.u32()).collect()
    }
}
