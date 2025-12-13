use std::thread::sleep;
use std::time::{Duration, Instant};

use redis::Commands;

use server_gateway::limits::get_current_rate_hits;
use server_gateway::limits::get_current_burst_hits;
use server_gateway::limits::get_current_connections;

fn wait_for_redis(url: &str, timeout: Duration) {
    let client = redis::Client::open(url).expect("failed to create redis client");
    let start = Instant::now();
    loop {
        match client.get_connection() {
            Ok(mut c) => {
                if redis::cmd("PING").query::<String>(&mut c).is_ok() {
                    return;
                }
            }
            Err(_) => {}
        }
        if start.elapsed() > timeout {
            panic!("Redis did not become ready in time");
        }
        sleep(Duration::from_millis(100));
    }
}

#[test]
fn rate_limit_window_and_expiry() {
    let url = "redis://127.0.0.1/";
    wait_for_redis(url, Duration::from_secs(10));
    let client = redis::Client::open(url).unwrap();

    let key = "test:rate_window";
    let mut conn = client.get_connection().unwrap();
    let _: () = redis::cmd("DEL").arg(key).query(&mut conn).unwrap();

    // window 800ms
    let window_ms = 800u64;

    let (count1, ttl1) = get_current_rate_hits::incr_rate_hit(&client, key, window_ms).expect("incr1");
    assert_eq!(count1, 1);
    assert!(ttl1 > 0);

    let (count2, _ttl2) = get_current_rate_hits::incr_rate_hit(&client, key, window_ms).expect("incr2");
    assert_eq!(count2, 2);

    let curr = get_current_rate_hits::get_rate_count(&client, key).expect("get_count");
    assert_eq!(curr, 2);

    sleep(Duration::from_millis(window_ms + 200));

    let curr_after = get_current_rate_hits::get_rate_count(&client, key).expect("get_count_after");
    assert_eq!(curr_after, 0);
}

#[test]
fn burst_limit_window() {
    let url = "redis://127.0.0.1/";
    wait_for_redis(url, Duration::from_secs(10));
    let client = redis::Client::open(url).unwrap();

    let key = "test:burst_window";
    let mut conn = client.get_connection().unwrap();
    let _: () = redis::cmd("DEL").arg(key).query(&mut conn).unwrap();

    let window_ms = 500u64;

    let (c1, _t1) = get_current_burst_hits::incr_burst_hit(&client, key, window_ms).expect("b1");
    assert_eq!(c1, 1);
    let (c2, _t2) = get_current_burst_hits::incr_burst_hit(&client, key, window_ms).expect("b2");
    assert_eq!(c2, 2);

    sleep(Duration::from_millis(window_ms + 200));

    let curr_after = get_current_burst_hits::get_burst_count(&client, key).expect("burst_after");
    assert_eq!(curr_after, 0);
}

#[test]
fn connection_incr_decr() {
    let url = "redis://127.0.0.1/";
    wait_for_redis(url, Duration::from_secs(10));
    let client = redis::Client::open(url).unwrap();

    let key = "test:conn_count";
    let mut conn = client.get_connection().unwrap();
    let _: () = redis::cmd("DEL").arg(key).query(&mut conn).unwrap();

    let v1 = get_current_connections::incr_connections(&client, key).expect("incr");
    assert_eq!(v1, 1);
    let v2 = get_current_connections::incr_connections(&client, key).expect("incr2");
    assert_eq!(v2, 2);
    let d1 = get_current_connections::decr_connections(&client, key).expect("decr");
    assert_eq!(d1, 1);
    let curr = get_current_connections::get_current_connections(&client, key).expect("get");
    assert_eq!(curr, 1);
    let d2 = get_current_connections::decr_connections(&client, key).expect("decr2");
    assert_eq!(d2, 0);
}
