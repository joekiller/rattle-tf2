//! Provides functionality relating to Steam TOTP. Based on
//! <https://github.com/DoctorMcKay/node-steam-totp>. Designed to be easy-to-use while providing
//! all necessary features.
//! 
//! This is a port of Julia Rose's [another-steam-totp](https://github.com/juliarose/another-steam-totp) 0.4.2, which
//! is under the MIT license (see `LICENSE`). It can't ask
//! Steam for the time, since Rattle has no HTTP client. Pass the time that you got to
//! [`get_offset_from_server_time`]. Its tests called `regression_..` show where it
//! differs on purpose.
//! 
//! # Usage
//! ```
//! use steam_totp::generate_auth_code;
//! 
//! let shared_secret = "000000000000000000000000000=";
//! let time_offset = None;
//! // Generates the 5-character time-based one-time password using
//! // your shared_secret.
//! let code = generate_auth_code(shared_secret, time_offset).unwrap();
//! 
//! assert_eq!(code.len(), 5);
//! ```

mod error;
mod tag;
mod decode;

pub use error::Error;
pub use tag::Tag;

use decode::decode_secret;
use std::time::{SystemTime, UNIX_EPOCH};
use digest::{base64, hex, hmac_sha1, sha1, Sha1Hash};

const CHARS: &[char] = &[
    '2', '3', '4', '5', '6', '7', '8', '9', 'B', 'C', 'D', 'F', 'G',
    'H', 'J', 'K', 'M', 'N', 'P', 'Q', 'R', 'T', 'V', 'W', 'X', 'Y',
];

/// Generates the 5-character authentication code to login to Steam using your base64-encoded or
/// hex-encoded `shared_secret`.
/// 
/// The `time_offset` is the number of seconds in which your system is **behind** Steam's servers.
/// Defaults to `0` if `None` is provided. [`get_offset_from_server_time`]
/// works it out.
/// 
/// # Examples
/// ```
/// use steam_totp::generate_auth_code;
/// 
/// let shared_secret = "000000000000000000000000000=";
/// let code = generate_auth_code(shared_secret, None).unwrap();
/// ```
pub fn generate_auth_code<T: AsRef<[u8]>>(
    shared_secret: T,
    time_offset: Option<i64>,
) -> Result<String, Error> {
    let timestamp = get_offset_timestamp(time_offset)?;
    
    generate_auth_code_for_time(shared_secret, timestamp)
}

/// Generates a confirmation key for responding to mobile confirmations using your base64-encoded
/// or hex-encoded `identity_secret`.
/// 
/// The `time_offset` is the number of seconds in which your system is **behind** Steam's servers.
/// Defaults to `0` if `None` is provided. [`get_offset_from_server_time`]
/// works it out.
/// 
/// Returns both the confirmation key and the timestamp used to generate the confirmation key,
/// these are required parameters when sending the request for
/// `https://steamcommunity.com/mobileconf/mobileconf/ajaxop`.
/// 
/// # Examples
/// ```
/// use steam_totp::{generate_confirmation_key, Tag};
/// 
/// let identity_secret = "000000000000000000000000000=";
/// let (code, timestamp) = generate_confirmation_key(identity_secret, Tag::Allow, None).unwrap();
/// ```
pub fn generate_confirmation_key<T: AsRef<[u8]>>(
    identity_secret: T,
    tag: Tag,
    time_offset: Option<i64>,
) -> Result<(String, u64), Error> {
    let timestamp = get_offset_timestamp(time_offset)?;
    let confirmation_key = generate_confirmation_key_for_time(identity_secret, tag, timestamp)?;
    
    Ok((confirmation_key, timestamp))
}

/// Gets the device ID for a given 64-bit `steamid`.
/// 
/// # Examples
/// ```
/// use steam_totp::get_device_id;
/// 
/// let steamid: u64 = 76561197960287930;
/// let device_id = get_device_id(steamid);
/// 
/// assert_eq!(device_id, "android:6d3f10d9-6369-a1ae-97a0-94df28b95192");
/// ```
pub fn get_device_id(steamid: u64) -> String {
    generate_device_id(steamid, None)
}

/// Gets the device ID for a given 64-bit `steamid` with a salt.
/// 
/// # Examples
/// ```
/// use steam_totp::get_device_id_with_salt;
/// 
/// let steamid: u64 = 76561197960287930;
/// let device_id = get_device_id_with_salt(steamid, "my_salt");
/// 
/// assert_eq!(device_id, "android:bf5ccd6c-3baf-53a8-b21d-7c2d8bb1e9bb");
/// ```
pub fn get_device_id_with_salt(steamid: u64, salt: &str) -> String {
    generate_device_id(steamid, Some(salt))
}

/// Gets the device ID for a given 64-bit `steamid` and an optional salt.
fn generate_device_id(steamid: u64, salt: Option<&str>) -> String {
    let hash = hex::encode(&sha1(format!("{steamid}{}", salt.unwrap_or("")).as_bytes()));
    // sourced from https://github.com/saskenuba/SteamHelper-rs/blob/37d890c1491677415562d6e7440fde64bbeef12e/crates/steam-totp/src/lib.rs#L124
    let (p1, rest) = hash.split_at(8);
    let (p2, rest) = rest.split_at(4);
    let (p3, rest) = rest.split_at(4);
    let (p4, rest) = rest.split_at(4);
    let (p5, _) = rest.split_at(12);
    
    format!("android:{p1}-{p2}-{p3}-{p4}-{p5}")
}

/// Gets your computer's current system time as a Unix timestamp.
fn current_timestamp() -> Result<u64, Error> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs())
}

/// Generates an auth code for the given time.
fn generate_auth_code_for_time<T: AsRef<[u8]>>(
    shared_secret: T,
    timestamp: u64,
) -> Result<String, Error> {
    // The time counts in steps of 30 seconds, and the code is good for one step.
    let hash = get_hmac_msg(shared_secret, &(timestamp / 30).to_be_bytes())?;
    // The hash's last 4 bits choose where to read 4 bytes. That is 15 at most, so they end by byte
    // 19 and the indices below are always inside its 20 bytes.
    let start = (hash[19] & 0x0F) as usize;
    let bytes = [hash[start], hash[start + 1], hash[start + 2], hash[start + 3]];
    // Without its top bit the number is the same whether it is read as signed or not.
    let mut full_code = u32::from_be_bytes(bytes) & 0x7FFFFFFF;
    let chars_len = CHARS.len() as u32;
    let code = (0..5)
        .map(|_i| {
            let char_code = CHARS[(full_code % chars_len) as usize];
            
            full_code /= chars_len;
            char_code
        })
        .collect::<String>();
    
    Ok(code)
}

/// Generates a confirmation key for the given time.
fn generate_confirmation_key_for_time<T: AsRef<[u8]>>(
    identity_secret: T,
    tag: Tag,
    timestamp: u64,
) -> Result<String, Error> {
    let timestamp_bytes = timestamp.to_be_bytes();
    let tag_string = tag.to_string();
    let tag_bytes = tag_string.as_bytes();
    let array = [&timestamp_bytes, tag_bytes].concat();
    
    Ok(base64::encode(&get_hmac_msg(identity_secret, &array)?))
}

/// Generates an hmac message.
fn get_hmac_msg<T: AsRef<[u8]>>(
    secret: T,
    bytes: &[u8],
) -> Result<Sha1Hash, Error> {
    let decoded = decode_secret(secret)?;
    
    // HMAC takes a key of any length, so nothing further down would notice.
    if decoded.is_empty() {
        return Err(Error::EmptySecret);
    }
    
    Ok(hmac_sha1(&decoded, bytes))
}

/// Gets how many seconds we are **behind** Steam's servers, given the time that they answered with.
/// 
/// This is the `server_time` of
/// `https://api.steampowered.com/ITwoFactorService/QueryTime/v1/`, as a Unix timestamp.
pub fn get_offset_from_server_time(server_time: i64) -> Result<i64, Error> {
    Ok(server_time.saturating_sub_unsigned(current_timestamp()?))
}

/// Gets the current timestamp adjusted by the provided time offset.
fn get_offset_timestamp(time_offset: Option<i64>) -> Result<u64, Error> {
    let current_timestamp = current_timestamp()?;
    let time_offset = time_offset.unwrap_or(0);
    
    // The offset is how far our clock is behind, so adding it gives Steam's time.
    Ok(current_timestamp.saturating_add_signed(time_offset))
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn generates_confirmation_key_for_time() {
        let identity_secret: &'static str = "000000000000000000000000000=";
        let timestamp = 1634603498;
        let hash = generate_confirmation_key_for_time(
            identity_secret,
            Tag::Allow,
            timestamp,
        ).unwrap();
        
        assert_eq!(hash, "9/OyNC3rk7VNsMFklzayOuznImU=");
    }
    
    #[test]
    fn generating_a_code_works() {
        let shared_secret = "000000000000000000000000000=";
        let timestamp = 1634603498;
        let code = generate_auth_code_for_time(shared_secret, timestamp).unwrap();
        
        assert_eq!(code, "2C5H2");
    }
    
    #[test]
    fn generating_a_code_from_hex_works() {
        // This is the same as `000000000000000000000000000=` (base64)
        let shared_secret = "D34D34D34D34D34D34D34D34D34D34D34D34D34D";
        let timestamp = 1634603498;
        let code = generate_auth_code_for_time(shared_secret, timestamp).unwrap();
        
        assert_eq!(code, "2C5H2");
    }
    
    #[test]
    fn gets_device_id() {
        let device_id = get_device_id(76561197960287930);
        
        assert_eq!(device_id, "android:6d3f10d9-6369-a1ae-97a0-94df28b95192");
    }
    
    // The tests below are new in the port. Each fails on another-steam-totp 0.4.2.
    
    // The original subtracts the offset, which doubles the clock's error.
    #[test]
    fn regression_the_offset_leads_to_the_servers_time() {
        for ahead in [-86_400, 86_400] {
            let server_time = current_timestamp().unwrap() as i64 + ahead;
            let offset = get_offset_from_server_time(server_time).unwrap();
            let timestamp = get_offset_timestamp(Some(offset)).unwrap() as i64;
            
            // The clock may tick between the calls.
            assert!((timestamp - server_time).abs() <= 1);
        }
        
        // This one overflowed.
        assert_eq!(get_offset_timestamp(Some(i64::MIN)).unwrap(), 0);
    }
    
    #[test]
    fn regression_an_empty_secret_is_refused() {
        assert!(matches!(generate_auth_code("", None), Err(Error::EmptySecret)));
    }
}
