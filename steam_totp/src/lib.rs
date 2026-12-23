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
mod generate;

pub use error::Error;
pub use generate::{
    generate_auth_code, generate_confirmation_key, get_device_id, get_device_id_with_salt, get_offset_from_server_time,
};
pub use tag::Tag;
