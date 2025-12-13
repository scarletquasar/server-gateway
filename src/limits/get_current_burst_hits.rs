use crate::shared::redis::StoreError;

pub fn incr_burst_hit(client: &redis::Client, key: &str, window_ms: u64) -> Result<(usize, i64), StoreError> {
	let mut conn = client.get_connection()?;
	let count: i64 = redis::cmd("INCR").arg(key).query(&mut conn)?;
	if count == 1 {
		let _: () = redis::cmd("PEXPIRE").arg(key).arg(window_ms).query(&mut conn)?;
	}
	let ttl: i64 = redis::cmd("PTTL").arg(key).query(&mut conn)?;
	Ok((count as usize, ttl))
}

pub fn get_burst_count(client: &redis::Client, key: &str) -> Result<usize, StoreError> {
	let mut conn = client.get_connection()?;
	let v: Option<i64> = redis::cmd("GET").arg(key).query(&mut conn)?;
	Ok(v.unwrap_or(0) as usize)
}
