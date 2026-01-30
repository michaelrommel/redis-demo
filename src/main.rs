use redis::Commands;

fn main() -> redis::RedisResult<()> {
    let client = redis::Client::open(
        "redis://localhost:6379",
        //"rediss://clustercfg.xxxxx.yyyyyy.memorydb.eu-central-1.amazonaws.com:6379",
    )
    .unwrap();
    let mut con = client.get_connection()?;

    let _: () = con.set("my_key", "Hello from Rust 2026!")?;

    let value: String = con.get("my_key")?;
    println!("Retrieved value: {}", value);

    Ok(())
}
