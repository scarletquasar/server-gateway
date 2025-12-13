use crate::shared::redis::StoreError;

pub fn get_pttl_ms(client: &redis::Client, key: &str) -> Result<i64, StoreError> {
	let mut conn = client.get_connection()?;
	let ttl: i64 = redis::cmd("PTTL").arg(key).query(&mut conn)?;
	Ok(ttl)
}
