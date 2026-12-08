use crate::frame::{BusFrame, MessageKind};
use serde::{de::DeserializeOwned, Serialize};
use zinkyte_common::{Result, ZinkyteError};

pub fn pack<T: Serialize>(kind: MessageKind, value: &T) -> Result<Vec<u8>> {
    let payload =
        serde_json::to_vec(value).map_err(|e| ZinkyteError::Protocol(e.to_string()))?;
    BusFrame { kind, payload }.encode()
}

pub fn unpack<T: DeserializeOwned>(raw: &[u8]) -> Result<(MessageKind, T)> {
    let frame = BusFrame::decode(raw)?;
    let val = serde_json::from_slice(&frame.payload)
        .map_err(|e| ZinkyteError::Protocol(e.to_string()))?;
    Ok((frame.kind, val))
}
