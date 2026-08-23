//! log-aggregator — Structured log aggregation service.
use std::io::{self, Read};

fn normalize(input: &str) -> String {
    input.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn main() -> io::Result<()> {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;
    let value = normalize(&input);
    println!("project=log-aggregator status=ready bytes={}", value.len());
    Ok(())
}
