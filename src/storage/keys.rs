use crate::storage::types::{FieldId, Result, RowId, StorageError, TableId};

const ROW_PREFIX: u8 = b'R';
const COL_PREFIX: u8 = b'C';

pub fn encode_row_key(table_id: TableId, row_id: RowId) -> Vec<u8> {
    let mut buf = Vec::with_capacity(13);
    buf.push(ROW_PREFIX);
    buf.extend_from_slice(&table_id.to_be_bytes());
    buf.extend_from_slice(&row_id.to_be_bytes());
    buf
}

pub fn encode_row_prefix(table_id: TableId) -> Vec<u8> {
    let mut buf = Vec::with_capacity(5);
    buf.push(ROW_PREFIX);
    buf.extend_from_slice(&table_id.to_be_bytes());
    buf
}

pub fn decode_row_id(key: &[u8]) -> Result<RowId> {
    if key.len() != 13 || key[0] != ROW_PREFIX {
        return Err(StorageError::InvalidKey);
    }
    let bytes: [u8; 8] = key[5..13]
        .try_into()
        .map_err(|_| StorageError::InvalidKey)?;
    Ok(u64::from_be_bytes(bytes))
}

pub fn encode_col_key(table_id: TableId, field_id: FieldId, row_id: RowId) -> Vec<u8> {
    let mut buf = Vec::with_capacity(17);
    buf.push(COL_PREFIX);
    buf.extend_from_slice(&table_id.to_be_bytes());
    buf.extend_from_slice(&field_id.to_be_bytes());
    buf.extend_from_slice(&row_id.to_be_bytes());
    buf
}

pub fn encode_col_prefix(table_id: TableId, field_id: FieldId) -> Vec<u8> {
    let mut buf = Vec::with_capacity(9);
    buf.push(COL_PREFIX);
    buf.extend_from_slice(&table_id.to_be_bytes());
    buf.extend_from_slice(&field_id.to_be_bytes());
    buf
}

pub fn decode_col_row_id(key: &[u8]) -> Result<RowId> {
    if key.len() != 17 || key[0] != COL_PREFIX {
        return Err(StorageError::InvalidKey);
    }
    let bytes: [u8; 8] = key[9..17]
        .try_into()
        .map_err(|_| StorageError::InvalidKey)?;
    Ok(u64::from_be_bytes(bytes))
}
