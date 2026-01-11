pub mod entrypoint;
pub mod error;
pub mod instruction;
pub mod processor;
pub mod state;

pub use trezoa_program;

trezoa_program::declare_id!("MyProgram1111111111111111111111111111111111");
