use digest::hex;
use std::fs::File;
use std::io::{self, Read};

/// A SHA1 hash value.
pub type Sha1HashValue = [u8; 20];

/// Creates a machine id from the given SHA-1 hash values.
pub fn create_machine_id_from_values(
    value_bb3: &Sha1HashValue,
    value_ff2: &Sha1HashValue,
    value_3b3: &Sha1HashValue,
) -> Vec<u8> {
    let mut buffer: Vec<u8> = Vec::with_capacity(155);
    let value_bb3 = get_c_string(&bytes_to_hex_string(value_bb3));
    let value_ff2 = get_c_string(&bytes_to_hex_string(value_ff2));
    let value_3b3 = get_c_string(&bytes_to_hex_string(value_3b3));
    
    buffer.push(0); // 1 byte, total 1
    buffer.extend_from_slice(&get_c_string("MessageObject")); // 14 bytes, total 15
    
    buffer.push(1); // 1 byte, total 16
    buffer.extend_from_slice(&get_c_string("BB3")); // 4 bytes, total 20
    buffer.extend_from_slice(&value_bb3); // 41 bytes, total 61
    
    buffer.push(1); // 1 byte, total 62
    buffer.extend_from_slice(&get_c_string("FF2")); // 4 bytes, total 66
    buffer.extend_from_slice(&value_ff2); // 41 bytes, total 107
    
    buffer.push(1); // 1 byte, total 108
    buffer.extend_from_slice(&get_c_string("3B3")); // 4 bytes, total 112
    buffer.extend_from_slice(&value_3b3); // 41 bytes, total 153
    
    buffer.push(8); // 1 byte, total 154
    buffer.push(8); // 1 byte, total 155
    buffer
}

/// Converts a byte slice to a hex string.
pub fn bytes_to_hex_string(input: &[u8]) -> String {
    hex::encode_upper(input)
}

/// Gets a random SHA1 hash value.
/// 
/// The original hashes a random `f32`, of which there are only 2^24, so two machines soon share
/// one. This hashes 20 random bytes, as many as the hash has.
pub fn get_random_hash_value() -> io::Result<Sha1HashValue> {
    let mut bytes = [0; 20];
    
    File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(create_sha1(&bytes))
}

/// Gets a SHA1 hash value for the given `key` and `account_name`.
pub fn get_account_name_hash_value<T: AsRef<str>>(key: &str, account_name: T) -> Sha1HashValue {
    create_sha1(format!("SteamUser Hash {} {}", key, account_name.as_ref()).as_bytes())
}

/// Gets a SHA1 hash value for the given `key` and `account_name`.
pub fn get_custom_hash_value<S: AsRef<str>>(value: S) -> Sha1HashValue {
    create_sha1(value.as_ref().as_bytes())
}

/// Gets a null-terminated (C string) byte vec from the given string.
pub fn get_c_string(input: &str) -> Vec<u8> {
    // A null byte inside would end the string early for whoever reads it.
    assert!(!input.as_bytes().contains(&0), "the string has a null byte");
    
    let mut bytes = input.as_bytes().to_vec();
    
    bytes.push(0);
    bytes
}

/// Creates a SHA1 byte slice from the given input.
fn create_sha1(input: &[u8]) -> Sha1HashValue {
    digest::sha1(input)
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_create_sha1() {
        let sha1 = create_sha1(b"test");
        
        assert_eq!(sha1.len(), 20);
    }
    
    #[test]
    fn tests_get_random_hash_value() {
        let hash_value = get_random_hash_value().unwrap();
        
        assert_eq!(hash_value.len(), 20);
    }
    
    #[test]
    fn tests_get_custom_hash_value() {
        let hash_value = get_custom_hash_value("test");
        
        assert_eq!(hash_value.len(), 20);
    }
    
    #[test]
    fn tests_get_account_name_hash_value() {
        let hash_value = get_account_name_hash_value("test", "test");
        
        assert_eq!(hash_value.len(), 20);
    }
    
    #[test]
    #[should_panic]
    fn test_get_random_hash_value() {
        get_c_string("\0");
    }
    
    #[test]
    fn tests_bytes_to_hex_string() {
        let bytes = vec![0, 1, 2, 3, 4, 5, 6, 7];
        let hex_string = bytes_to_hex_string(&bytes);
        
        assert_eq!(hex_string, "0001020304050607");
    }
    
    #[test]
    fn tests_get_c_string_bytes() {
        let bytes = get_c_string("test");
        
        assert_eq!(bytes.as_slice().len(), 5);
        assert_eq!([116, 101, 115, 116, 0], bytes.as_slice());
    }
    
    // New in the port.
    #[test]
    fn regression_random_hash_values_differ() {
        assert_ne!(get_random_hash_value().unwrap(), get_random_hash_value().unwrap());
    }
}
