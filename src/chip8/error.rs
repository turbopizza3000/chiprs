/// Errors that stop the CPU. The frontend decides how to react.
#[derive(Debug, thiserror::Error)]
pub enum EmuError {
    /// The instruction is not a valid CHIP-8 opcode.
    #[error("unknown opcode {raw:#06x} at pc={pc:#05x}")]
    UnknownOpcode { raw: u16, pc: usize },
    /// A call (2NNN) was made with the stack already full.
    #[error("stack overflow")]
    StackOverflow,
    /// A return (00EE) was executed with an empty stack.
    #[error("stack underflow")]
    StackUnderflow,
    /// A memory access went past the end of RAM.
    #[error("address {addr:#06x} out of bounds")]
    OutOfBounds { addr: usize },
}
