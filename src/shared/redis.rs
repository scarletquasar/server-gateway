use std::fmt;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use redis::Commands;

#[derive(Debug)]
pub enum StoreError {
	Redis(redis::RedisError),
	NotFound,
	Other(String),
}

impl fmt::Display for StoreError {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			StoreError::Redis(e) => write!(f, "Redis error: {}", e),
			StoreError::NotFound => write!(f, "Key not found"),
			StoreError::Other(s) => write!(f, "{}", s),
		}
	}
}

impl From<redis::RedisError> for StoreError {
	fn from(e: redis::RedisError) -> Self {
		StoreError::Redis(e)
	}
}

pub trait KeyValueStore: Send + Sync {
	fn get(&self, key: &str) -> Result<Option<String>, StoreError>;
	fn set(&self, key: &str, value: &str, ttl_ms: Option<u64>) -> Result<(), StoreError>;
	fn delete(&self, key: &str) -> Result<(), StoreError>;
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RedisConfig {
	pub url: Option<String>,
	pub host: Option<String>,
	pub port: Option<u16>,
	pub username: Option<String>,
	pub password: Option<String>,
	pub use_tls: Option<bool>,
}

#[derive(Clone)]
pub struct RedisStore {
	client: redis::Client,
}

impl RedisStore {
	pub fn from_config(cfg: &RedisConfig) -> Result<Self, StoreError> {
		let url = if let Some(ref u) = cfg.url {
			u.clone()
		} else {
			let host = cfg.host.as_ref().map(|s| s.as_str()).unwrap_or("127.0.0.1");
			let port = cfg.port.unwrap_or(6379);
			let scheme = if cfg.use_tls.unwrap_or(false) { "rediss" } else { "redis" };

			let mut auth = String::new();
			match (&cfg.username, &cfg.password) {
				(Some(user), Some(pw)) => {
					auth.push_str(user);
					auth.push(':');
					auth.push_str(pw);
					auth.push('@');
				}
				(Some(user), None) => {
					auth.push_str(user);
					auth.push('@');
				}
				(None, Some(pw)) => {
					auth.push(':');
					auth.push_str(pw);
					auth.push('@');
				}
				(None, None) => {}
			}

			format!("{}://{}{}:{}", scheme, auth, host, port)
		};

		let client = redis::Client::open(url.as_str())?;
		Ok(RedisStore { client })
	}

	pub fn test_connection(&self, timeout_ms: Option<u64>) -> Result<(), StoreError> {
		let mut conn = self.client.get_connection()?;
		if let Some(_ms) = timeout_ms {
			let _: () = redis::cmd("PING").query(&mut conn)?;
		} else {
			let _: () = redis::cmd("PING").query(&mut conn)?;
		}
		Ok(())
	}

	pub fn client(&self) -> redis::Client {
		self.client.clone()
	}
}

impl KeyValueStore for RedisStore {
	fn get(&self, key: &str) -> Result<Option<String>, StoreError> {
		let mut conn = self.client.get_connection()?;
		let res: Option<String> = conn.get(key)?;
		Ok(res)
	}

	fn set(&self, key: &str, value: &str, ttl_ms: Option<u64>) -> Result<(), StoreError> {
		let mut conn = self.client.get_connection()?;
		if let Some(ms) = ttl_ms {
			let _: () = redis::cmd("SET")
				.arg(key)
				.arg(value)
				.arg("PX")
				.arg(ms)
				.query(&mut conn)?;
		} else {
			let _: () = conn.set(key, value)?;
		}
		Ok(())
	}

	fn delete(&self, key: &str) -> Result<(), StoreError> {
		let mut conn = self.client.get_connection()?;
		let _: () = redis::cmd("DEL").arg(key).query(&mut conn)?;
		Ok(())
	}
}

pub fn create_redis_store(cfg: &RedisConfig) -> Result<Arc<dyn KeyValueStore>, StoreError> {
	let s = RedisStore::from_config(cfg)?;
	Ok(Arc::new(s))
}
