use std::fmt;

pub type ProgramResult = Result<(), ProgramError>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProgramError {
    EmptyInstruction,
    UnknownInstruction { discriminant: u8 },
    MalformedInput { expected: &'static str },
    TrailingBytes { count: usize },
    AccountMissing { index: usize },
    AccountDataTooSmall { index: usize, expected: usize, actual: usize },
    Custom(&'static str),
}

impl fmt::Display for ProgramError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyInstruction => write!(f, "instruction data is empty"),
            Self::UnknownInstruction { discriminant } => {
                write!(f, "unknown instruction discriminant {discriminant}")
            }
            Self::MalformedInput { expected } => write!(f, "malformed input while decoding {expected}"),
            Self::TrailingBytes { count } => write!(f, "instruction data has {count} trailing byte(s)"),
            Self::AccountMissing { index } => write!(f, "missing account at index {index}"),
            Self::AccountDataTooSmall { index, expected, actual } => write!(
                f,
                "account {index} data too small: expected at least {expected} bytes, got {actual}"
            ),
            Self::Custom(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for ProgramError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ProgramId(pub [u8; 32]);

impl ProgramId {
    pub const fn new(bytes: [u8; 32]) -> Self {
        Self(bytes)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountMeta {
    pub index: u8,
    pub is_signer: bool,
    pub is_writable: bool,
}

impl AccountMeta {
    pub const fn new(index: u8, is_signer: bool, is_writable: bool) -> Self {
        Self {
            index,
            is_signer,
            is_writable,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instruction {
    pub program_id: ProgramId,
    pub accounts: Vec<AccountMeta>,
    pub data: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountInfo {
    pub key: [u8; 32],
    pub owner: ProgramId,
    pub is_signer: bool,
    pub is_writable: bool,
    pub data: Vec<u8>,
}

impl AccountInfo {
    pub fn new(key: [u8; 32], owner: ProgramId, data_len: usize) -> Self {
        Self {
            key,
            owner,
            is_signer: false,
            is_writable: true,
            data: vec![0; data_len],
        }
    }

    pub fn read_u64_le(&self, index: usize, offset: usize) -> Result<u64, ProgramError> {
        let end = offset + 8;
        if self.data.len() < end {
            return Err(ProgramError::AccountDataTooSmall {
                index,
                expected: end,
                actual: self.data.len(),
            });
        }
        let mut bytes = [0u8; 8];
        bytes.copy_from_slice(&self.data[offset..end]);
        Ok(u64::from_le_bytes(bytes))
    }

    pub fn write_u64_le(&mut self, index: usize, offset: usize, value: u64) -> ProgramResult {
        let end = offset + 8;
        if self.data.len() < end {
            return Err(ProgramError::AccountDataTooSmall {
                index,
                expected: end,
                actual: self.data.len(),
            });
        }
        self.data[offset..end].copy_from_slice(&value.to_le_bytes());
        Ok(())
    }
}

pub trait Encode {
    fn encode(&self, out: &mut Vec<u8>);
}

pub trait Decode: Sized {
    const EXPECTED: &'static str;
    fn decode(input: &mut &[u8]) -> Result<Self, ProgramError>;
}

pub fn reject_trailing(input: &[u8]) -> ProgramResult {
    if input.is_empty() {
        Ok(())
    } else {
        Err(ProgramError::TrailingBytes { count: input.len() })
    }
}

macro_rules! impl_int_codec {
    ($ty:ty, $len:expr, $name:literal) => {
        impl Encode for $ty {
            fn encode(&self, out: &mut Vec<u8>) {
                out.extend_from_slice(&self.to_le_bytes());
            }
        }

        impl Decode for $ty {
            const EXPECTED: &'static str = $name;

            fn decode(input: &mut &[u8]) -> Result<Self, ProgramError> {
                if input.len() < $len {
                    return Err(ProgramError::MalformedInput { expected: Self::EXPECTED });
                }
                let (head, tail) = input.split_at($len);
                *input = tail;
                let mut bytes = [0u8; $len];
                bytes.copy_from_slice(head);
                Ok(<$ty>::from_le_bytes(bytes))
            }
        }
    };
}

impl_int_codec!(u8, 1, "u8");
impl_int_codec!(u16, 2, "u16");
impl_int_codec!(u32, 4, "u32");
impl_int_codec!(u64, 8, "u64");
impl_int_codec!(i64, 8, "i64");

impl Encode for bool {
    fn encode(&self, out: &mut Vec<u8>) {
        (*self as u8).encode(out);
    }
}

impl Decode for bool {
    const EXPECTED: &'static str = "bool";

    fn decode(input: &mut &[u8]) -> Result<Self, ProgramError> {
        match u8::decode(input)? {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(ProgramError::MalformedInput { expected: Self::EXPECTED }),
        }
    }
}

