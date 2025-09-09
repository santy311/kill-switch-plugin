use litesvm::types::FailedTransactionMetadata;
use litesvm::{error::LiteSVMError, types::TransactionMetadata, LiteSVM};
use solana_sdk::{
    instruction::{AccountMeta, Instruction},
    message::{v0, VersionedMessage},
    pubkey::Pubkey,
    signature::Keypair,
    signer::Signer,
    system_program,
    sysvar::rent,
    transaction::VersionedTransaction,
};
use std::str::FromStr;

// Program ID from lib.rs
const PROGRAM_ID: &str = "5gYtt9eGEvarxvNWxkM5DD8SsGQB8zbQnqUpDZDMtrtm";

fn setup_svm_and_program() -> (LiteSVM, Keypair, Pubkey) {
    let mut svm = LiteSVM::new();
    let fee_payer = Keypair::new();

    // Airdrop SOL to fee payer
    svm.airdrop(&fee_payer.pubkey(), 100000000).unwrap();

    let program_id = Pubkey::from_str(PROGRAM_ID).unwrap();
    svm.add_program_from_file(program_id, "./target/deploy/kill_switch_plugin.so")
        .unwrap();

    (svm, fee_payer, program_id)
}

fn derive_kill_switch_pda(program_id: Pubkey, app_id: &[u8; 32]) -> (Pubkey, u8) {
    Pubkey::find_program_address(&[b"kill-switch", app_id], &program_id)
}

fn create_initialize_state_ix(
    program_id: Pubkey,
    payer: &Keypair,
    kill_switch_pda: Pubkey,
    app_id: [u8; 32],
    number_of_accounts: u8,
    account_pubkeys: &[Pubkey],
) -> Instruction {
    let mut data = vec![0u8]; // discriminator for InitializeState
    data.extend_from_slice(&app_id);
    data.push(number_of_accounts); // u8, not u64

    // Add all account pubkeys
    for pubkey in account_pubkeys {
        data.extend_from_slice(pubkey.as_ref());
    }

    Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(payer.pubkey(), true),
            AccountMeta::new(kill_switch_pda, false),
            AccountMeta::new_readonly(rent::id(), false),
            AccountMeta::new_readonly(system_program::id(), false),
        ],
        data,
    }
}

fn create_kill_ix(
    program_id: Pubkey,
    payer: &Keypair,
    kill_switch_pda: Pubkey,
    app_id: [u8; 32],
    bump: u8,
) -> Instruction {
    let mut data = vec![1u8]; // discriminator for Kill
    data.extend_from_slice(&app_id);
    data.push(bump);

    Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(payer.pubkey(), true),
            AccountMeta::new(kill_switch_pda, false),
        ],
        data,
    }
}

fn create_enable_ix(
    program_id: Pubkey,
    payer: &Keypair,
    kill_switch_pda: Pubkey,
    app_id: [u8; 32],
    bump: u8,
) -> Instruction {
    let mut data = vec![2u8]; // discriminator for Enable
    data.extend_from_slice(&app_id);
    data.push(bump);

    Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(payer.pubkey(), true),
            AccountMeta::new(kill_switch_pda, false),
        ],
        data,
    }
}

fn execute_instruction(
    svm: &mut LiteSVM,
    payer: &Keypair,
    instruction: Instruction,
) -> Result<TransactionMetadata, FailedTransactionMetadata> {
    let msg =
        v0::Message::try_compile(&payer.pubkey(), &[instruction], &[], svm.latest_blockhash())
            .unwrap();
    let tx = VersionedTransaction::try_new(VersionedMessage::V0(msg), &[payer]).unwrap();
    svm.send_transaction(tx)
}

#[test]
fn test_initialize_state() {
    let (mut svm, fee_payer, program_id) = setup_svm_and_program();

    // Create app_id and account pubkeys
    let app_id = [1u8; 32];
    let account1 = Keypair::new();
    let account2 = Keypair::new();
    let account3 = Keypair::new();
    let account_pubkeys = vec![account1.pubkey(), account2.pubkey(), account3.pubkey()];

    // Derive PDA
    let (kill_switch_pda, bump) = derive_kill_switch_pda(program_id, &app_id);

    // Create and execute initialize instruction
    let ix = create_initialize_state_ix(
        program_id,
        &fee_payer,
        kill_switch_pda,
        app_id,
        3u8, // number_of_accounts
        &account_pubkeys,
    );

    let result = execute_instruction(&mut svm, &fee_payer, ix).unwrap();
    println!(
        "Initialize state - CU consumed: {}",
        result.compute_units_consumed
    );

    // Verify the account was created and has correct data
    let account_data = svm.get_account(&kill_switch_pda).unwrap().data;
    assert!(!account_data.is_empty());

    // Check that the kill switch is initially disabled (first byte should be 0)
    assert_eq!(account_data[0], 0);

    // Check that the number of accounts is stored correctly
    assert_eq!(account_data[1], 3);

    // Verify the account pubkeys are stored correctly
    let stored_pubkeys = &account_data[2..];
    for (i, expected_pubkey) in account_pubkeys.iter().enumerate() {
        let start = i * 32;
        let end = start + 32;
        let stored_pubkey = Pubkey::new_from_array(stored_pubkeys[start..end].try_into().unwrap());
        assert_eq!(stored_pubkey, *expected_pubkey);
    }
}

#[test]
fn test_enable_kill_switch() {
    let (mut svm, fee_payer, program_id) = setup_svm_and_program();

    // Create app_id and account pubkeys
    let app_id = [2u8; 32];
    let account1 = Keypair::new();
    let account2 = Keypair::new();
    let account_pubkeys = vec![account1.pubkey(), account2.pubkey()];

    // Airdrop to accounts that will be used as signers
    svm.airdrop(&account1.pubkey(), 100000000).unwrap();
    svm.airdrop(&account2.pubkey(), 100000000).unwrap();

    // Derive PDA
    let (kill_switch_pda, bump) = derive_kill_switch_pda(program_id, &app_id);

    // Initialize the kill switch
    let init_ix = create_initialize_state_ix(
        program_id,
        &fee_payer,
        kill_switch_pda,
        app_id,
        2u8,
        &account_pubkeys,
    );
    let result = execute_instruction(&mut svm, &fee_payer, init_ix).unwrap();
    println!(
        "Initialize state - CU consumed: {}",
        result.compute_units_consumed
    );
    println!("result: {:?}", result);

    // Enable the kill switch using account1 (who is in the authorized list)
    let enable_ix = create_enable_ix(program_id, &account1, kill_switch_pda, app_id, bump);
    let result = execute_instruction(&mut svm, &account1, enable_ix).unwrap();
    println!(
        "Enable kill switch - CU consumed: {}",
        result.compute_units_consumed
    );
    println!("result: {:?}", result);

    // Verify the kill switch is now enabled
    let account_data = svm.get_account(&kill_switch_pda).unwrap().data;
    assert_eq!(account_data[0], 1); // Should be enabled (1)
}

#[test]
fn test_kill_switch() {
    let (mut svm, fee_payer, program_id) = setup_svm_and_program();

    // Create app_id and account pubkeys
    let app_id = [3u8; 32];
    let account1 = Keypair::new();
    let account2 = Keypair::new();
    let account_pubkeys = vec![account1.pubkey(), account2.pubkey()];

    // Airdrop to accounts that will be used as signers
    svm.airdrop(&account1.pubkey(), 100000000).unwrap();
    svm.airdrop(&account2.pubkey(), 100000000).unwrap();

    // Derive PDA
    let (kill_switch_pda, bump) = derive_kill_switch_pda(program_id, &app_id);

    // Initialize the kill switch
    let init_ix = create_initialize_state_ix(
        program_id,
        &fee_payer,
        kill_switch_pda,
        app_id,
        2u8,
        &account_pubkeys,
    );
    execute_instruction(&mut svm, &fee_payer, init_ix).unwrap();

    // Enable the kill switch first
    let enable_ix = create_enable_ix(program_id, &account1, kill_switch_pda, app_id, bump);
    execute_instruction(&mut svm, &account1, enable_ix).unwrap();

    // Verify it's enabled
    let account_data = svm.get_account(&kill_switch_pda).unwrap().data;
    assert_eq!(account_data[0], 1);

    // Now kill the switch using account2 (who is in the authorized list)
    let kill_ix = create_kill_ix(program_id, &account2, kill_switch_pda, app_id, bump);
    let result = execute_instruction(&mut svm, &account2, kill_ix).unwrap();
    println!(
        "Kill switch - CU consumed: {}",
        result.compute_units_consumed
    );

    // Verify the kill switch is now disabled
    let account_data = svm.get_account(&kill_switch_pda).unwrap().data;
    assert_eq!(account_data[0], 0); // Should be disabled (0)
}

#[test]
fn test_kill_switch_not_enabled_error() {
    let (mut svm, fee_payer, program_id) = setup_svm_and_program();

    // Create app_id and account pubkeys
    let app_id = [4u8; 32];
    let account1 = Keypair::new();
    let account_pubkeys = vec![account1.pubkey()];

    // Airdrop to account that will be used as signer
    svm.airdrop(&account1.pubkey(), 100000000).unwrap();

    // Derive PDA
    let (kill_switch_pda, bump) = derive_kill_switch_pda(program_id, &app_id);

    // Initialize the kill switch (but don't enable it)
    let init_ix = create_initialize_state_ix(
        program_id,
        &fee_payer,
        kill_switch_pda,
        app_id,
        1u8,
        &account_pubkeys,
    );
    execute_instruction(&mut svm, &fee_payer, init_ix).unwrap();

    // Try to kill the switch without enabling it first - should fail
    let kill_ix = create_kill_ix(program_id, &account1, kill_switch_pda, app_id, bump);
    let result = execute_instruction(&mut svm, &account1, kill_ix);
    assert!(result.is_err());
}

#[test]
fn test_unauthorized_kill_attempt() {
    let (mut svm, fee_payer, program_id) = setup_svm_and_program();

    // Create app_id and account pubkeys
    let app_id = [5u8; 32];
    let account1 = Keypair::new();
    let account2 = Keypair::new();
    let unauthorized_account = Keypair::new();
    let account_pubkeys = vec![account1.pubkey(), account2.pubkey()];

    // Airdrop to all accounts
    svm.airdrop(&account1.pubkey(), 100000000).unwrap();
    svm.airdrop(&account2.pubkey(), 100000000).unwrap();
    svm.airdrop(&unauthorized_account.pubkey(), 100000000)
        .unwrap();

    // Derive PDA
    let (kill_switch_pda, bump) = derive_kill_switch_pda(program_id, &app_id);

    // Initialize the kill switch
    let init_ix = create_initialize_state_ix(
        program_id,
        &fee_payer,
        kill_switch_pda,
        app_id,
        2u8,
        &account_pubkeys,
    );
    execute_instruction(&mut svm, &fee_payer, init_ix).unwrap();

    // Enable the kill switch
    let enable_ix = create_enable_ix(program_id, &account1, kill_switch_pda, app_id, bump);
    execute_instruction(&mut svm, &account1, enable_ix).unwrap();

    // Try to kill the switch with unauthorized account - should fail
    let kill_ix = create_kill_ix(
        program_id,
        &unauthorized_account,
        kill_switch_pda,
        app_id,
        bump,
    );
    let result = execute_instruction(&mut svm, &unauthorized_account, kill_ix);
    assert!(result.is_err());
}

#[test]
fn test_unauthorized_enable_attempt() {
    let (mut svm, fee_payer, program_id) = setup_svm_and_program();

    // Create app_id and account pubkeys
    let app_id = [6u8; 32];
    let account1 = Keypair::new();
    let unauthorized_account = Keypair::new();
    let account_pubkeys = vec![account1.pubkey()];

    // Airdrop to unauthorized account
    svm.airdrop(&unauthorized_account.pubkey(), 100000000)
        .unwrap();

    // Derive PDA
    let (kill_switch_pda, bump) = derive_kill_switch_pda(program_id, &app_id);

    // Initialize the kill switch
    let init_ix = create_initialize_state_ix(
        program_id,
        &fee_payer,
        kill_switch_pda,
        app_id,
        1u8,
        &account_pubkeys,
    );
    execute_instruction(&mut svm, &fee_payer, init_ix).unwrap();

    // Try to enable the kill switch with unauthorized account - should fail
    let enable_ix = create_enable_ix(
        program_id,
        &unauthorized_account,
        kill_switch_pda,
        app_id,
        bump,
    );
    let result = execute_instruction(&mut svm, &unauthorized_account, enable_ix);
    assert!(result.is_err());
}

#[test]
fn test_multiple_enable_operations() {
    let (mut svm, fee_payer, program_id) = setup_svm_and_program();

    // Create app_id and account pubkeys
    let app_id = [7u8; 32];
    let account1 = Keypair::new();
    let account2 = Keypair::new();
    let account3 = Keypair::new();
    let account_pubkeys = vec![account1.pubkey(), account2.pubkey(), account3.pubkey()];

    // Airdrop to accounts that will be used as signers
    svm.airdrop(&account1.pubkey(), 100000000).unwrap();
    svm.airdrop(&account2.pubkey(), 100000000).unwrap();
    svm.airdrop(&account3.pubkey(), 100000000).unwrap();

    // Derive PDA
    let (kill_switch_pda, bump) = derive_kill_switch_pda(program_id, &app_id);

    // Initialize the kill switch
    let init_ix = create_initialize_state_ix(
        program_id,
        &fee_payer,
        kill_switch_pda,
        app_id,
        3,
        &account_pubkeys,
    );
    execute_instruction(&mut svm, &fee_payer, init_ix).unwrap();

    // Enable the kill switch multiple times with different accounts
    let enable_ix1 = create_enable_ix(program_id, &account1, kill_switch_pda, app_id, bump);
    execute_instruction(&mut svm, &account1, enable_ix1).unwrap();

    let enable_ix2 = create_enable_ix(program_id, &account2, kill_switch_pda, app_id, bump);
    execute_instruction(&mut svm, &account2, enable_ix2).unwrap();

    let enable_ix3 = create_enable_ix(program_id, &account3, kill_switch_pda, app_id, bump);
    execute_instruction(&mut svm, &account3, enable_ix3).unwrap();

    // Verify the enabled count is 3
    let account_data = svm.get_account(&kill_switch_pda).unwrap().data;
    assert_eq!(account_data[0], 3); // Should have 3 enabled accounts
}

#[test]
fn test_pda_validation() {
    let (mut svm, fee_payer, program_id) = setup_svm_and_program();

    // Create app_id
    let app_id = [8u8; 32];
    let account1 = Keypair::new();
    let account_pubkeys = vec![account1.pubkey()];

    // Derive correct PDA
    let (kill_switch_pda, bump) = derive_kill_switch_pda(program_id, &app_id);

    // Try to use wrong PDA - should fail
    let wrong_pda = Keypair::new().pubkey();
    let init_ix = Instruction {
        program_id,
        accounts: vec![
            AccountMeta::new(fee_payer.pubkey(), true),
            AccountMeta::new(wrong_pda, false),
            AccountMeta::new_readonly(rent::id(), false),
            AccountMeta::new_readonly(system_program::id(), false),
        ],
        data: {
            let mut data = vec![0u8]; // discriminator
            data.extend_from_slice(&app_id);
            data.extend_from_slice(&1u64.to_le_bytes());
            data.extend_from_slice(account1.pubkey().as_ref());
            data
        },
    };

    let result = execute_instruction(&mut svm, &fee_payer, init_ix);
    assert!(result.is_err());
}

#[test]
fn test_complete_workflow() {
    let (mut svm, fee_payer, program_id) = setup_svm_and_program();

    // Create app_id and account pubkeys
    let app_id = [9u8; 32];
    let admin1 = Keypair::new();
    let admin2 = Keypair::new();
    let admin3 = Keypair::new();
    let account_pubkeys = vec![admin1.pubkey(), admin2.pubkey(), admin3.pubkey()];

    // Airdrop to all admins
    svm.airdrop(&admin1.pubkey(), 100000000).unwrap();
    svm.airdrop(&admin2.pubkey(), 100000000).unwrap();
    svm.airdrop(&admin3.pubkey(), 100000000).unwrap();

    // Derive PDA
    let (kill_switch_pda, bump) = derive_kill_switch_pda(program_id, &app_id);

    // Step 1: Initialize the kill switch
    let init_ix = create_initialize_state_ix(
        program_id,
        &fee_payer,
        kill_switch_pda,
        app_id,
        3,
        &account_pubkeys,
    );
    let result = execute_instruction(&mut svm, &fee_payer, init_ix).unwrap();
    println!(
        "Step 1 - Initialize: CU consumed: {}",
        result.compute_units_consumed
    );

    // Verify initial state
    let account_data = svm.get_account(&kill_switch_pda).unwrap().data;
    assert_eq!(account_data[0], 0); // Not enabled
    assert_eq!(account_data[1], 3); // 3 accounts

    // Step 2: Enable the kill switch (admin1)
    let enable_ix1 = create_enable_ix(program_id, &admin1, kill_switch_pda, app_id, bump);
    let result = execute_instruction(&mut svm, &admin1, enable_ix1).unwrap();
    println!(
        "Step 2 - Enable (admin1): CU consumed: {}",
        result.compute_units_consumed
    );

    // Verify enabled by admin1
    let account_data = svm.get_account(&kill_switch_pda).unwrap().data;
    assert_eq!(account_data[0], 1); // 1 enabled

    // Step 3: Enable the kill switch (admin2)
    let enable_ix2 = create_enable_ix(program_id, &admin2, kill_switch_pda, app_id, bump);
    let result = execute_instruction(&mut svm, &admin2, enable_ix2).unwrap();
    println!(
        "Step 3 - Enable (admin2): CU consumed: {}",
        result.compute_units_consumed
    );

    // Verify enabled by admin2
    let account_data = svm.get_account(&kill_switch_pda).unwrap().data;
    assert_eq!(account_data[0], 2); // 2 enabled

    // Step 4: Kill the switch (admin3)
    let kill_ix = create_kill_ix(program_id, &admin3, kill_switch_pda, app_id, bump);
    let result = execute_instruction(&mut svm, &admin3, kill_ix).unwrap();
    println!(
        "Step 4 - Kill (admin3): CU consumed: {}",
        result.compute_units_consumed
    );

    // Verify killed
    let account_data = svm.get_account(&kill_switch_pda).unwrap().data;
    assert_eq!(account_data[0], 0); // Disabled again

    // Step 5: Try to kill again (should fail - not enabled)
    let kill_ix2 = create_kill_ix(program_id, &admin1, kill_switch_pda, app_id, bump);
    let result = execute_instruction(&mut svm, &admin1, kill_ix2);
    assert!(result.is_err());

    println!("Complete workflow test passed!");
}
