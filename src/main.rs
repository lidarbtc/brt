use base64::{engine::general_purpose, Engine as _};
use blake2::{digest::consts::U32, Blake2b, Digest};
use rayon::prelude::*;
use std::env;
use std::process;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Instant;

type Blake2b256 = Blake2b<U32>;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() != 2 {
        println!("Usage: {} <base64_encoded_hash>", args[0]);
        process::exit(1);
    }

    let target = args[1].clone();
    let start = Instant::now();
    let charset = "abcdefghijklmnopqrstuvwxyz".as_bytes();
    let found = Arc::new(AtomicBool::new(false));

    println!("Finding original text for hash: {}", target);

    for len in 1..=8 {
        if found.load(Ordering::Relaxed) {
            break;
        }

        println!("Trying length: {}", len);
        let total_combinations = charset.len().pow(len as u32);

        let found_combination = (0..total_combinations)
            .into_par_iter()
            .find_any(|&combination| {
                if found.load(Ordering::Relaxed) {
                    return false;
                }

                let mut text = vec![0u8; len];
                let mut remaining = combination;

                for i in (0..len).rev() {
                    let char_index = remaining % charset.len();
                    text[i] = charset[char_index];
                    remaining /= charset.len();
                }

                let mut hasher = Blake2b256::new();
                hasher.update(&text);
                let hash = hasher.finalize();
                let hash_b64 = general_purpose::STANDARD.encode(hash);

                if hash_b64 == target {
                    found.store(true, Ordering::Relaxed);
                    println!("Found! Original text: {}", String::from_utf8_lossy(&text));
                    println!("Time taken: {:?}", start.elapsed());
                    true
                } else {
                    false
                }
            });

        if found_combination.is_some() {
            break;
        }
    }

    if !found.load(Ordering::Relaxed) {
        println!("No match found after trying all combinations.");
        println!("Time taken: {:?}", start.elapsed());
    }
}
