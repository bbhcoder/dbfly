use crate::storage::types::{FieldId, FieldValue, Result, RowId, StorageError, TableId};

const IDX_PREFIX: u8 = b'I';

pub fn value_type_tag(v: &FieldValue) -> Option<u8> {
    match v {
        FieldValue::Bool(_) => Some(1),
        FieldValue::Int(_) => Some(2),
        FieldValue::Float(_) => Some(3),
        FieldValue::Text(_) => Some(4),
        _ => None,
    }
}

fn encode_f64(f: f64) -> [u8; 8] {
    let bits = f.to_bits();
    let ordered = if bits & (1u64 << 63) != 0 { !bits } else { bits ^ (1u64 << 63) };
    ordered.to_be_bytes()
}

pub fn encode_sortable_value(v: &FieldValue) -> Option<Vec<u8>> {
    match v {
        FieldValue::Bool(b) => Some(vec![1, u8::from(*b)]),
        FieldValue::Int(i) => {
            let mut out = Vec::with_capacity(9);
            out.push(2);
            out.extend_from_slice(&((*i as u64) ^ (1u64 << 63)).to_be_bytes());
            Some(out)
        }
        FieldValue::Float(f) => {
            let mut out = Vec::with_capacity(9);
            out.push(3);
            out.extend_from_slice(&encode_f64(*f));
            Some(out)
        }
        FieldValue::Text(s) => {
            let mut out = Vec::with_capacity(s.len() + 2);
            out.push(4);
            out.extend_from_slice(s.as_bytes());
            out.push(0);
            Some(out)
        }
        _ => None,
    }
}

pub fn encode_index_val_prefix(table_id: TableId, field_id: FieldId, val: &FieldValue) -> Option<Vec<u8>> {
    let encoded = encode_sortable_value(val)?;
    let mut buf = Vec::with_capacity(9 + encoded.len());
    buf.push(IDX_PREFIX);
    buf.extend_from_slice(&table_id.to_be_bytes());
    buf.extend_from_slice(&field_id.to_be_bytes());
    buf.extend_from_slice(&encoded);
    Some(buf)
}

pub fn encode_index_key(table_id: TableId, field_id: FieldId, val: &FieldValue, row_id: RowId) -> Option<Vec<u8>> {
    let mut buf = encode_index_val_prefix(table_id, field_id, val)?;
    buf.extend_from_slice(&row_id.to_be_bytes());
    Some(buf)
}

pub fn encode_index_type_prefix(table_id: TableId, field_id: FieldId, tag: u8) -> Vec<u8> {
    let mut buf = Vec::with_capacity(10);
    buf.push(IDX_PREFIX);
    buf.extend_from_slice(&table_id.to_be_bytes());
    buf.extend_from_slice(&field_id.to_be_bytes());
    buf.push(tag);
    buf
}

pub fn decode_index_row_id(key: &[u8]) -> Result<RowId> {
    if key.len() < 18 || key[0] != IDX_PREFIX {
        return Err(StorageError::InvalidKey);
    }
    let start = key.len() - 8;
    let bytes: [u8; 8] = key[start..].try_into().map_err(|_| StorageError::InvalidKey)?;
    Ok(u64::from_be_bytes(bytes))
}
