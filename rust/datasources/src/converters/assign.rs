use crate::datasource_error::DatasourceError;
use crate::result::Result;
use crate::row::Row;
use crate::value::Value;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use uuid::Uuid;

pub type AssignCells<'a> = &'a dyn Fn(&str, &Value) -> Result<Value>;

pub fn assigned(_name: &str, value: &Value) -> Result<Value> {
    Ok(value.clone())
}

fn cell(from: &Row, name: &str, cells: AssignCells<'_>) -> Result<Option<Value>> {
    match from.get(name) {
        Some(value) => {
            let cell = cells(name, value)?;
            Ok(if cell == Value::Null {
                None
            } else {
                Some(cell)
            })
        }
        None => Ok(None),
    }
}

fn unexpected(name: &str, cell: &Value, want: &str) -> DatasourceError {
    DatasourceError::message(format!("Cannot assign {cell:?} to {want} {name}"))
}

pub fn assign_i32(from: &Row, name: &str, cells: AssignCells<'_>) -> Result<i32> {
    Ok(match cell(from, name, cells)? {
        Some(Value::Int(n)) => i32::try_from(n).map_err(|_| unexpected(name, &Value::Int(n), "i32"))?,
        _ => 0,
    })
}

pub fn assign_i32_opt(from: &Row, name: &str, cells: AssignCells<'_>) -> Result<Option<i32>> {
    Ok(match cell(from, name, cells)? {
        Some(Value::Int(n)) => {
            Some(i32::try_from(n).map_err(|_| unexpected(name, &Value::Int(n), "i32"))?)
        }
        _ => None,
    })
}

pub fn assign_i64(from: &Row, name: &str, cells: AssignCells<'_>) -> Result<i64> {
    Ok(match cell(from, name, cells)? {
        Some(Value::Int(n)) => n,
        _ => 0,
    })
}

pub fn assign_i64_opt(from: &Row, name: &str, cells: AssignCells<'_>) -> Result<Option<i64>> {
    Ok(match cell(from, name, cells)? {
        Some(Value::Int(n)) => Some(n),
        _ => None,
    })
}

pub fn assign_u16(from: &Row, name: &str, cells: AssignCells<'_>) -> Result<u16> {
    Ok(match cell(from, name, cells)? {
        Some(Value::Int(n)) => u16::try_from(n).map_err(|_| unexpected(name, &Value::Int(n), "u16"))?,
        _ => 0,
    })
}

pub fn assign_u16_opt(from: &Row, name: &str, cells: AssignCells<'_>) -> Result<Option<u16>> {
    Ok(match cell(from, name, cells)? {
        Some(Value::Int(n)) => {
            Some(u16::try_from(n).map_err(|_| unexpected(name, &Value::Int(n), "u16"))?)
        }
        _ => None,
    })
}

pub fn assign_u32(from: &Row, name: &str, cells: AssignCells<'_>) -> Result<u32> {
    Ok(match cell(from, name, cells)? {
        Some(Value::Int(n)) => u32::try_from(n).map_err(|_| unexpected(name, &Value::Int(n), "u32"))?,
        _ => 0,
    })
}

pub fn assign_u32_opt(from: &Row, name: &str, cells: AssignCells<'_>) -> Result<Option<u32>> {
    Ok(match cell(from, name, cells)? {
        Some(Value::Int(n)) => {
            Some(u32::try_from(n).map_err(|_| unexpected(name, &Value::Int(n), "u32"))?)
        }
        _ => None,
    })
}

pub fn assign_u64(from: &Row, name: &str, cells: AssignCells<'_>) -> Result<u64> {
    Ok(match cell(from, name, cells)? {
        Some(Value::Int(n)) => u64::try_from(n).map_err(|_| unexpected(name, &Value::Int(n), "u64"))?,
        _ => 0,
    })
}

pub fn assign_u64_opt(from: &Row, name: &str, cells: AssignCells<'_>) -> Result<Option<u64>> {
    Ok(match cell(from, name, cells)? {
        Some(Value::Int(n)) => {
            Some(u64::try_from(n).map_err(|_| unexpected(name, &Value::Int(n), "u64"))?)
        }
        _ => None,
    })
}

pub fn assign_bool(from: &Row, name: &str, cells: AssignCells<'_>) -> Result<bool> {
    Ok(match cell(from, name, cells)? {
        Some(Value::Bool(flag)) => flag,
        _ => false,
    })
}

pub fn assign_bool_opt(from: &Row, name: &str, cells: AssignCells<'_>) -> Result<Option<bool>> {
    Ok(match cell(from, name, cells)? {
        Some(Value::Bool(flag)) => Some(flag),
        _ => None,
    })
}

pub fn assign_string(from: &Row, name: &str, cells: AssignCells<'_>) -> Result<String> {
    Ok(match cell(from, name, cells)? {
        Some(Value::Text(text)) => text,
        _ => String::new(),
    })
}

pub fn assign_string_opt(from: &Row, name: &str, cells: AssignCells<'_>) -> Result<Option<String>> {
    Ok(match cell(from, name, cells)? {
        Some(Value::Text(text)) => Some(text),
        _ => None,
    })
}

pub fn assign_uuid(from: &Row, name: &str, cells: AssignCells<'_>) -> Result<Uuid> {
    Ok(match cell(from, name, cells)? {
        Some(Value::Uuid(id)) => id,
        _ => Uuid::nil(),
    })
}

pub fn assign_uuid_opt(from: &Row, name: &str, cells: AssignCells<'_>) -> Result<Option<Uuid>> {
    Ok(match cell(from, name, cells)? {
        Some(Value::Uuid(id)) => Some(id),
        _ => None,
    })
}

pub fn assign_datetime(from: &Row, name: &str, cells: AssignCells<'_>) -> Result<DateTime<Utc>> {
    Ok(match cell(from, name, cells)? {
        Some(Value::DateTime(date)) => date,
        _ => DateTime::<Utc>::default(),
    })
}

pub fn assign_datetime_opt(
    from: &Row,
    name: &str,
    cells: AssignCells<'_>,
) -> Result<Option<DateTime<Utc>>> {
    Ok(match cell(from, name, cells)? {
        Some(Value::DateTime(date)) => Some(date),
        _ => None,
    })
}

pub fn assign_binary(from: &Row, name: &str, cells: AssignCells<'_>) -> Result<Vec<u8>> {
    Ok(match cell(from, name, cells)? {
        Some(Value::Binary(bytes)) => bytes,
        _ => Vec::new(),
    })
}

pub fn assign_binary_opt(from: &Row, name: &str, cells: AssignCells<'_>) -> Result<Option<Vec<u8>>> {
    Ok(match cell(from, name, cells)? {
        Some(Value::Binary(bytes)) => Some(bytes),
        _ => None,
    })
}

pub fn assign_decimal(from: &Row, name: &str, cells: AssignCells<'_>) -> Result<Decimal> {
    Ok(match cell(from, name, cells)? {
        Some(Value::Decimal(number)) => number,
        _ => Decimal::ZERO,
    })
}

pub fn assign_decimal_opt(from: &Row, name: &str, cells: AssignCells<'_>) -> Result<Option<Decimal>> {
    Ok(match cell(from, name, cells)? {
        Some(Value::Decimal(number)) => Some(number),
        _ => None,
    })
}

pub fn assign_f64(from: &Row, name: &str, cells: AssignCells<'_>) -> Result<f64> {
    Ok(match cell(from, name, cells)? {
        Some(Value::Float(n)) => n,
        _ => 0.0,
    })
}

pub fn assign_f64_opt(from: &Row, name: &str, cells: AssignCells<'_>) -> Result<Option<f64>> {
    Ok(match cell(from, name, cells)? {
        Some(Value::Float(n)) => Some(n),
        _ => None,
    })
}
