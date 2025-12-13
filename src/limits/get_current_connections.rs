use crate::shared::redis::StoreError;

pub fn incr_connections(client: &redis::Client, key: &str) -> Result<usize, StoreError> {
    let mut conn = client.get_connection()?;
    let val: i64 = redis::cmd("INCR").arg(key).query(&mut conn)?;
    Ok(val as usize)
}

pub fn decr_connections(client: &redis::Client, key: &str) -> Result<usize, StoreError> {
    let mut conn = client.get_connection()?;
    let val: i64 = redis::cmd("DECR").arg(key).query(&mut conn)?;
    Ok(val as usize)
}

pub fn get_current_connections(client: &redis::Client, key: &str) -> Result<usize, StoreError> {
    let mut conn = client.get_connection()?;
    let val: Option<i64> = redis::cmd("GET").arg(key).query(&mut conn)?;
    Ok(val.unwrap_or(0) as usize)
}