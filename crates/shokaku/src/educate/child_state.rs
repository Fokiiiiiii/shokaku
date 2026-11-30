use crate::{player::store::StoreError, proto::ChildInfo};
use prost::Message;

pub(super) const INVALID: u32 = 1;
pub(super) fn decode_child(data: Option<&[u8]>) -> Result<ChildInfo, u32> {
    let bytes = data.ok_or(INVALID)?;
    let child = ChildInfo::decode(bytes).map_err(|_| INVALID)?;
    if !crate::operations::challenge_requests::valid_educate_state(&child.encode_to_vec()) {
        return Err(INVALID);
    }
    Ok(child)
}

pub(super) fn store_result(result: Result<(), StoreError<u32>>) -> u32 {
    match result {
        Ok(()) => 0,
        Err(StoreError::Rejected(code)) => code,
        Err(StoreError::Persist(_)) => INVALID,
    }
}
