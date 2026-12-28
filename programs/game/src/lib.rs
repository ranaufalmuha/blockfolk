#![no_std]

//! Minimal Pinocchio SBF smoke program (P0-06).
//!
//! Instruction envelope: `[protocol_version u8][opcode u8][payload]`.
//! Account layout (49 bytes, explicit offsets, no `repr(C)` casts):
//! `[discriminator 8][schema_version u8][authority 32][counter u64 LE]`.

use pinocchio::{
    error::ProgramError, no_allocator, nostd_panic_handler, program_entrypoint, AccountView,
    Address, ProgramResult,
};

program_entrypoint!(process_instruction);
no_allocator!();
nostd_panic_handler!();

pub const PROTOCOL_VERSION: u8 = 1;

pub const OP_INITIALIZE: u8 = 0;
pub const OP_UPDATE: u8 = 1;

pub const DISCRIMINATOR: [u8; 8] = *b"BFOLKAC1";
pub const SCHEMA_VERSION: u8 = 1;

const OFF_DISCRIMINATOR: usize = 0;
const OFF_SCHEMA: usize = 8;
const OFF_AUTHORITY: usize = 9;
const OFF_COUNTER: usize = 41;
pub const ACCOUNT_LEN: usize = 49;

const ENVELOPE_LEN: usize = 2;
const PAYLOAD_LEN: usize = 8;
const INSTRUCTION_LEN: usize = ENVELOPE_LEN + PAYLOAD_LEN;

#[derive(Debug, PartialEq, Eq)]
pub enum Instruction {
    Initialize { initial: u64 },
    Update { delta: u64 },
}

/// Decode and validate the versioned instruction envelope.
pub fn decode_instruction(data: &[u8]) -> Result<Instruction, ProgramError> {
    if data.len() != INSTRUCTION_LEN {
        return Err(ProgramError::InvalidInstructionData);
    }
    if data[0] != PROTOCOL_VERSION {
        return Err(ProgramError::InvalidInstructionData);
    }
    let value = u64::from_le_bytes([
        data[2], data[3], data[4], data[5], data[6], data[7], data[8], data[9],
    ]);
    match data[1] {
        OP_INITIALIZE => Ok(Instruction::Initialize { initial: value }),
        OP_UPDATE => Ok(Instruction::Update { delta: value }),
        _ => Err(ProgramError::InvalidInstructionData),
    }
}

fn read_u64_le(data: &[u8], offset: usize) -> Result<u64, ProgramError> {
    let end = offset
        .checked_add(8)
        .ok_or(ProgramError::InvalidAccountData)?;
    let bytes: [u8; 8] = data
        .get(offset..end)
        .ok_or(ProgramError::InvalidAccountData)?
        .try_into()
        .map_err(|_| ProgramError::InvalidAccountData)?;
    Ok(u64::from_le_bytes(bytes))
}

/// Initialize a fresh, zeroed program-owned account buffer.
pub fn initialize_account_data(
    data: &mut [u8],
    authority: &Address,
    initial: u64,
) -> Result<(), ProgramError> {
    if data.len() != ACCOUNT_LEN {
        return Err(ProgramError::InvalidAccountData);
    }
    if data.iter().any(|byte| *byte != 0) {
        return Err(ProgramError::AccountAlreadyInitialized);
    }
    data[OFF_DISCRIMINATOR..OFF_SCHEMA].copy_from_slice(&DISCRIMINATOR);
    data[OFF_SCHEMA] = SCHEMA_VERSION;
    data[OFF_AUTHORITY..OFF_COUNTER].copy_from_slice(authority.as_ref());
    data[OFF_COUNTER..ACCOUNT_LEN].copy_from_slice(&initial.to_le_bytes());
    Ok(())
}

/// Validate account discriminator/version and return stored authority + counter.
pub fn decode_account_data(data: &[u8]) -> Result<(Address, u64), ProgramError> {
    if data.len() != ACCOUNT_LEN {
        return Err(ProgramError::InvalidAccountData);
    }
    if data[OFF_DISCRIMINATOR..OFF_SCHEMA] != DISCRIMINATOR {
        return Err(ProgramError::InvalidAccountData);
    }
    if data[OFF_SCHEMA] != SCHEMA_VERSION {
        return Err(ProgramError::InvalidAccountData);
    }
    let mut authority_bytes = [0u8; 32];
    authority_bytes.copy_from_slice(&data[OFF_AUTHORITY..OFF_COUNTER]);
    let counter = read_u64_le(data, OFF_COUNTER)?;
    Ok((Address::from(authority_bytes), counter))
}

/// Checked mutation: signer must equal stored authority, counter += delta.
pub fn update_account_data(
    data: &mut [u8],
    signer: &Address,
    delta: u64,
) -> Result<u64, ProgramError> {
    let (authority, counter) = decode_account_data(data)?;
    if &authority != signer {
        return Err(ProgramError::IncorrectAuthority);
    }
    let next = counter
        .checked_add(delta)
        .ok_or(ProgramError::ArithmeticOverflow)?;
    data[OFF_COUNTER..ACCOUNT_LEN].copy_from_slice(&next.to_le_bytes());
    Ok(next)
}

fn single_account(accounts: &mut [AccountView]) -> Result<&mut AccountView, ProgramError> {
    if accounts.len() != 1 {
        return Err(ProgramError::NotEnoughAccountKeys);
    }
    Ok(&mut accounts[0])
}

pub fn process_instruction(
    program_id: &Address,
    accounts: &mut [AccountView],
    instruction_data: &[u8],
) -> ProgramResult {
    let instruction = decode_instruction(instruction_data)?;
    let account = single_account(accounts)?;

    if !account.is_signer() {
        return Err(ProgramError::MissingRequiredSignature);
    }
    if !account.is_writable() {
        return Err(ProgramError::InvalidArgument);
    }
    if !account.owned_by(program_id) {
        return Err(ProgramError::IncorrectProgramId);
    }

    match instruction {
        Instruction::Initialize { initial } => {
            let authority = account.address().clone();
            let mut data = account.try_borrow_mut()?;
            initialize_account_data(&mut data, &authority, initial)
        }
        Instruction::Update { delta } => {
            let signer = account.address().clone();
            let mut data = account.try_borrow_mut()?;
            update_account_data(&mut data, &signer, delta)?;
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn authority() -> Address {
        Address::from([7u8; 32])
    }

    fn other() -> Address {
        Address::from([9u8; 32])
    }

    fn ix(version: u8, opcode: u8, value: u64) -> [u8; INSTRUCTION_LEN] {
        let mut out = [0u8; INSTRUCTION_LEN];
        out[0] = version;
        out[1] = opcode;
        out[2..].copy_from_slice(&value.to_le_bytes());
        out
    }

    #[test]
    fn decode_valid_instructions() {
        assert_eq!(
            decode_instruction(&ix(PROTOCOL_VERSION, OP_INITIALIZE, 42)),
            Ok(Instruction::Initialize { initial: 42 })
        );
        assert_eq!(
            decode_instruction(&ix(PROTOCOL_VERSION, OP_UPDATE, 5)),
            Ok(Instruction::Update { delta: 5 })
        );
    }

    #[test]
    fn decode_rejects_bad_version_opcode_and_length() {
        assert_eq!(
            decode_instruction(&ix(PROTOCOL_VERSION + 1, OP_INITIALIZE, 0)),
            Err(ProgramError::InvalidInstructionData)
        );
        assert_eq!(
            decode_instruction(&ix(PROTOCOL_VERSION, 2, 0)),
            Err(ProgramError::InvalidInstructionData)
        );
        let good = ix(PROTOCOL_VERSION, OP_UPDATE, 1);
        assert_eq!(
            decode_instruction(&good[..INSTRUCTION_LEN - 1]),
            Err(ProgramError::InvalidInstructionData)
        );
        let mut longer = [0u8; INSTRUCTION_LEN + 1];
        longer[..INSTRUCTION_LEN].copy_from_slice(&good);
        assert_eq!(
            decode_instruction(&longer),
            Err(ProgramError::InvalidInstructionData)
        );
        assert_eq!(
            decode_instruction(&[]),
            Err(ProgramError::InvalidInstructionData)
        );
    }

    #[test]
    fn init_then_update_happy_path() {
        let mut data = [0u8; ACCOUNT_LEN];
        initialize_account_data(&mut data, &authority(), 10).unwrap();
        let (stored, counter) = decode_account_data(&data).unwrap();
        assert_eq!(stored, authority());
        assert_eq!(counter, 10);

        let next = update_account_data(&mut data, &authority(), 32).unwrap();
        assert_eq!(next, 42);
        assert_eq!(decode_account_data(&data).unwrap().1, 42);
    }

    #[test]
    fn init_rejects_bad_length_and_already_initialized() {
        let mut short = [0u8; ACCOUNT_LEN - 1];
        assert_eq!(
            initialize_account_data(&mut short, &authority(), 0),
            Err(ProgramError::InvalidAccountData)
        );
        let mut long = [0u8; ACCOUNT_LEN + 1];
        assert_eq!(
            initialize_account_data(&mut long, &authority(), 0),
            Err(ProgramError::InvalidAccountData)
        );
        let mut data = [0u8; ACCOUNT_LEN];
        initialize_account_data(&mut data, &authority(), 1).unwrap();
        assert_eq!(
            initialize_account_data(&mut data, &authority(), 1),
            Err(ProgramError::AccountAlreadyInitialized)
        );
    }

    #[test]
    fn account_rejects_bad_length_discriminator_and_version() {
        let mut data = [0u8; ACCOUNT_LEN];
        initialize_account_data(&mut data, &authority(), 1).unwrap();

        assert_eq!(
            decode_account_data(&data[..ACCOUNT_LEN - 1]),
            Err(ProgramError::InvalidAccountData)
        );
        let mut extra = [0u8; ACCOUNT_LEN + 1];
        extra[..ACCOUNT_LEN].copy_from_slice(&data);
        assert_eq!(
            decode_account_data(&extra),
            Err(ProgramError::InvalidAccountData)
        );

        let mut bad_disc = data;
        bad_disc[0] ^= 0xff;
        assert_eq!(
            decode_account_data(&bad_disc),
            Err(ProgramError::InvalidAccountData)
        );

        let mut bad_ver = data;
        bad_ver[OFF_SCHEMA] = SCHEMA_VERSION + 1;
        assert_eq!(
            decode_account_data(&bad_ver),
            Err(ProgramError::InvalidAccountData)
        );
    }

    #[test]
    fn update_rejects_wrong_authority_and_overflow() {
        let mut data = [0u8; ACCOUNT_LEN];
        initialize_account_data(&mut data, &authority(), 10).unwrap();
        assert_eq!(
            update_account_data(&mut data, &other(), 1),
            Err(ProgramError::IncorrectAuthority)
        );
        // State unchanged after rejected update.
        assert_eq!(decode_account_data(&data).unwrap().1, 10);

        let mut max_data = [0u8; ACCOUNT_LEN];
        initialize_account_data(&mut max_data, &authority(), u64::MAX).unwrap();
        assert_eq!(
            update_account_data(&mut max_data, &authority(), 1),
            Err(ProgramError::ArithmeticOverflow)
        );
        assert_eq!(decode_account_data(&max_data).unwrap().1, u64::MAX);
    }
}
