use arch_program::compute_budget;
use arch_program::sanitized::ArchMessage;
use arch_program::{account::AccountMeta, instruction::Instruction, pubkey::Pubkey};
use arch_sdk::blocking::ArchRpcClient;
use arch_sdk::{build_and_sign_transaction, with_secret_key_file, Config};
use borsh::BorshSerialize;

#[derive(BorshSerialize)]
pub struct CreateAccountParams {
    /// Identifier for the new account
    pub name: String,
}

/// Creates a new account in the program with the specified parameters
///
/// # Arguments
/// * `program_id` - The public key of the program that will process this instruction
/// * `account_pubkey` - The public key of the new account being created
///
/// # Returns
/// * `Result<()>` - Success or error status of the account creation
pub fn create_new_account(program_id: Pubkey, name: String) -> std::io::Result<()> {
    let config = Config::localnet();
    let client = ArchRpcClient::new(&config);

    let (account_keypair, account_pubkey) = with_secret_key_file(".test_account.json")?;
    let (payer_keypair, payer_pubkey) = with_secret_key_file(".test_account.json")?;
    client
        .create_and_fund_account_with_faucet(&payer_keypair)
        .unwrap();

    // Step 1: Package the parameters needed for account creation
    let params = CreateAccountParams { name };

    // Step 2: Create the instruction that will be sent to the program
    // This instruction contains all the necessary information for account creation
    let instruction = Instruction {
        program_id, // The program that will process this instruction
        accounts: vec![
            AccountMeta {
                pubkey: account_pubkey, // The account being created
                is_signer: true,        // This account must sign the transaction
                is_writable: true,      // The account's data will be modified
            },
            AccountMeta::new(payer_pubkey, true),
        ],
        data: borsh::to_vec(&params).map_err(|e| {
            std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                format!("borsh serialize error: {}", e),
            )
        })?, // Serialize the parameters into bytes
    };

    // Step 3: Sign and send the instruction to the network
    // The account_pubkey is included in the signers list as it needs to authorize this action
    let transaction = build_and_sign_transaction(
        ArchMessage::new(
            &[
                compute_budget::ComputeBudgetInstruction::set_compute_unit_limit(1_400_000),
                instruction,
            ],
            Some(payer_pubkey),
            client.get_best_finalized_block_hash().unwrap(),
        ),
        vec![account_keypair, payer_keypair],
        config.network,
    )
    .expect("Failed to build and sign transaction");

    let txid = client.send_transaction(transaction).unwrap();
    let block_transactions = client.wait_for_processed_transaction(&txid).unwrap();

    // Step 4: Confirm successful account creation
    println!(
        "Account created successfully with transaction: {:?}",
        block_transactions
    );
    Ok(())
}
