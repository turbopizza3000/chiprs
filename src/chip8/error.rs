#[derive(Debug, thiserror::Error)]
pub enum EmuError {
    #[error("unknown opcode {raw:#06x} at pc={pc:#05x}")]
    UnknownOpcode { raw: u16, pc: usize },
    #[error("stack overflow")]
    StackOverflow,
    #[error("stack underflow")]
    StackUnderflow,
    #[error("address {addr:#06x} out of bounds")]
    OutOfBounds { addr: usize },
}
