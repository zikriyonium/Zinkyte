use crc32fast::Hasher;
use zinkyte_common::{Result, ZinkyteError};

pub const MAGIC: [u8; 4] = *b"ZKTY";
pub const HEADER_LEN: usize = 13; // 4 magic + 1 kind + 4 len + 4 crc32

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageKind {
    CrawlTask = 1,
    ExtractedDoc = 2,
    SearchRequest = 3,
    SearchResponse = 4,
    SignalPing = 5,
}

impl TryFrom<u8> for MessageKind {
    type Error = ZinkyteError;

    fn try_from(v: u8) -> Result<Self> {
        match v {
            1 => Ok(Self::CrawlTask),
            2 => Ok(Self::ExtractedDoc),
            3 => Ok(Self::SearchRequest),
            4 => Ok(Self::SearchResponse),
            5 => Ok(Self::SignalPing),
            _ => Err(ZinkyteError::Protocol(format!("unknown message kind: {v}"))),
        }
    }
}

#[derive(Debug, Clone)]
pub struct BusFrame {
    pub kind: MessageKind,
    pub payload: Vec<u8>,
}

impl BusFrame {
    pub fn encode(&self) -> Result<Vec<u8>> {
        let len: u32 = self
            .payload
            .len()
            .try_into()
            .map_err(|_| ZinkyteError::Protocol("payload exceeds u32".into()))?;
        let mut hasher = Hasher::new();
        hasher.update(&self.payload);
        let crc = hasher.finalize();

        let mut out = Vec::with_capacity(HEADER_LEN + self.payload.len());
        out.extend_from_slice(&MAGIC);
        out.push(self.kind as u8);
        out.extend_from_slice(&len.to_be_bytes());
        out.extend_from_slice(&crc.to_be_bytes());
        out.extend_from_slice(&self.payload);
        Ok(out)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self> {
        if bytes.len() < HEADER_LEN {
            return Err(ZinkyteError::Protocol("frame too short".into()));
        }
        if bytes[0..4] != MAGIC {
            return Err(ZinkyteError::Protocol("invalid Ziktiyine magic".into()));
        }
        let kind = MessageKind::try_from(bytes[4])?;
        let len = u32::from_be_bytes(bytes[5..9].try_into().unwrap()) as usize;
        let expected_crc = u32::from_be_bytes(bytes[9..13].try_into().unwrap());

        if bytes.len() < HEADER_LEN + len {
            return Err(ZinkyteError::Protocol("truncated payload".into()));
        }
        let payload = &bytes[HEADER_LEN..HEADER_LEN + len];
        let mut hasher = Hasher::new();
        hasher.update(payload);
        if hasher.finalize() != expected_crc {
            return Err(ZinkyteError::Protocol("CRC32 mismatch".into()));
        }

        Ok(Self {
            kind,
            payload: payload.to_vec(),
        })
    }
}
