//! What the intrinsic functions of JSONPath states and the functions Step
//! Functions adds to JSONata have in common.

use rand::{Rng as _, SeedableRng as _};
use serde_json::Value;
use sha2::Digest as _;

/// The most items `States.ArrayRange` and `$range` may make.
const MAX_RANGE: usize = 1000;

pub(crate) fn partition(items: &[Value], size: i64) -> Result<Value, String> {
    let size = usize::try_from(size)
        .ok()
        .filter(|s| *s > 0)
        .ok_or("the chunk size must be a positive integer")?;
    Ok(items
        .chunks(size)
        .map(|c| Value::Array(c.to_vec()))
        .collect())
}

pub(crate) fn range(first: i64, last: i64, step: i64) -> Result<Vec<i64>, String> {
    if step == 0 {
        return Err("the increment must not be zero".into());
    }
    let mut out = Vec::new();
    let mut next = Some(first);
    while let Some(n) = next.filter(|n| if step > 0 { *n <= last } else { *n >= last }) {
        if out.len() == MAX_RANGE {
            return Err(format!("the range has more than {MAX_RANGE} items"));
        }
        out.push(n);
        next = n.checked_add(step);
    }
    Ok(out)
}

pub(crate) fn hash(data: &Value, algorithm: &str) -> Result<String, String> {
    let text = match data {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    };
    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }
    Ok(match algorithm {
        "MD5" => hex(&md5::Md5::digest(&text)),
        "SHA-1" => hex(&sha1::Sha1::digest(&text)),
        "SHA-256" => hex(&sha2::Sha256::digest(&text)),
        "SHA-384" => hex(&sha2::Sha384::digest(&text)),
        "SHA-512" => hex(&sha2::Sha512::digest(&text)),
        other => return Err(format!("unknown hash algorithm '{other}'")),
    })
}

/// A number in `0..1`; the same one every time for the same seed ( though
/// not the one AWS gives for it ).
pub fn random(seed: Option<i64>) -> f64 {
    match seed {
        Some(seed) => rand::rngs::StdRng::seed_from_u64(seed as u64).random(),
        None => rand::random(),
    }
}

pub(crate) fn uuid() -> String {
    uuid::Uuid::new_v4().to_string()
}
