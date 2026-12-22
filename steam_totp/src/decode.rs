//! Helper methods for decoding secrets into the required format.

use crate::Error;
use digest::{base64, hex};

/// Decodes a secret from either base64 or hex encoding.
pub fn decode_secret<T: AsRef<[u8]>>(secret: T) -> Result<Vec<u8>, Error> {
    // Attempt to decode the secret as hex if it is hex-encoded. This should fail if the secret is
    // base64-encoded.
    let decoded = if let Some(decoded) = hex::decode(secret.as_ref()) {
        decoded
    } else {
        // Decode from base64
        base64::decode(secret.as_ref())?
    };
    
    Ok(decoded)
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn decode_hex_works() {
        let text = "48656c6c6f";
        let decoded = hex::decode(text.as_bytes()).unwrap();
        
        assert_eq!(decoded, b"Hello");
    }
    
    #[test]
    fn hex_value_works() {
        assert_eq!(hex::digit(b'0'), Some(0));
        assert_eq!(hex::digit(b'9'), Some(9));
        assert_eq!(hex::digit(b'a'), Some(10));
        assert_eq!(hex::digit(b'f'), Some(15));
        assert_eq!(hex::digit(b'A'), Some(10));
        assert_eq!(hex::digit(b'F'), Some(15));
        assert_eq!(hex::digit(b'G'), None);
    }
}
