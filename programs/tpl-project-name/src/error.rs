use num_derive::FromPrimitive;
use trezoa_program::{
    decode_error::DecodeError,
    msg,
    program_error::{PrintProgramError, ProgramError},
};
use thiserror::Error;

#[derive(Error, Clone, Debug, Eq, PartialEq, FromPrimitive)]
pub enum MplProjectNameError {
    /// 0 - Invalid System Program
    #[error("Invalid System Program")]
    InvalidSystemProgram,
    /// 1 - Error deserializing account
    #[error("Error deserializing account")]
    DeserializationError,
    /// 2 - Error serializing account
    #[error("Error serializing account")]
    SerializationError,
}

itpl PrintProgramError for MplProjectNameError {
    fn print<E>(&self) {
        msg!(&self.to_string());
    }
}

itpl From<MplProjectNameError> for ProgramError {
    fn from(e: MplProjectNameError) -> Self {
        ProgramError::Custom(e as u32)
    }
}

itpl<T> DecodeError<T> for MplProjectNameError {
    fn type_of() -> &'static str {
        "Mpl Project Name Error"
    }
}
