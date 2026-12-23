#![warn(missing_docs)]

//! Used for generating Steam machine IDs. Machine IDs are most commonly supplied to Steam when 
//! logging in.
//! 
//! This is a port of Julia Rose's [steam-machine-id](https://github.com/juliarose/steam-machine-id) 0.2.0, which
//! is under the MIT license (see `LICENSE`). [`MachineID::random`]
//! reads `/dev/urandom` and returns an error if it can't. Its tests called `regression_..` show where it
//! differs on purpose.
//! 
//! # Usage
//! 
//! Generating random machine IDs.
//! ```
//! use steam_machine_id::MachineID;
//! 
//! // Creates a random machine ID.
//! let machine_id = MachineID::random().unwrap();
//! ```
//! 
//! Consuming a generated machine ID for a login request.
//! ```
//! use steam_machine_id::MachineID;
//! 
//! struct LoginRequest {
//!     machine_id: Vec<u8>,
//! }
//! 
//! // Creates a machine ID from the given account name.
//! let machine_id = MachineID::from_account_name("accountname");
//! let login = LoginRequest {
//!     // Converts the machine ID into a binary message object.
//!     machine_id: machine_id.into(),
//! };
//! ```

mod helpers;
mod machine_id;

pub use machine_id::MachineID;
