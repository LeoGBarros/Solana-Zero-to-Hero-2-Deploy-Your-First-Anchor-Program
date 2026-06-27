use anchor_lang::{
    solana_program::instruction::Instruction, AccountDeserialize, InstructionData, ToAccountMetas,
};
use solana_client::rpc_client::RpcClient;
use solana_commitment_config::CommitmentConfig;
use solana_keypair::read_keypair_file;
use solana_message::{Message, VersionedMessage};
use solana_signer::Signer;
use solana_transaction::versioned::VersionedTransaction;

const DEVNET_URL: &str = "https://api.devnet.solana.com";

fn main() {
    let wallet_path = shellexpand_home("~/.config/solana/id.json");
    let payer = read_keypair_file(&wallet_path).expect("failed to read wallet keypair");

    let client = RpcClient::new_with_commitment(DEVNET_URL, CommitmentConfig::confirmed());

    let program_id = counter::id();
    let (counter_pda, _bump) = anchor_lang::prelude::Pubkey::find_program_address(
        &[counter::constants::COUNTER_SEED],
        &program_id,
    );

    println!("Program ID: {program_id}");
    println!("Counter PDA: {counter_pda}");
    println!("Payer/authority: {}", payer.pubkey());

    match client.get_account(&counter_pda) {
        Ok(account) => {
            let mut data: &[u8] = &account.data;
            let state = counter::state::Counter::try_deserialize(&mut data)
                .expect("failed to deserialize existing Counter account");
            println!(
                "Counter already initialized (count = {}). Skipping initialize.",
                state.count
            );
        }
        Err(_) => {
            let ix = Instruction::new_with_bytes(
                program_id,
                &counter::instruction::Initialize {}.data(),
                counter::accounts::Initialize {
                    payer: payer.pubkey(),
                    counter: counter_pda,
                    system_program: anchor_lang::solana_program::system_program::ID,
                }
                .to_account_metas(None),
            );
            let sig = send_ix(&client, ix, &payer);
            println!("initialize tx: {sig}");
            println!("Explorer: https://explorer.solana.com/tx/{sig}?cluster=devnet");
        }
    }

    let ix = Instruction::new_with_bytes(
        program_id,
        &counter::instruction::Increment {}.data(),
        counter::accounts::Increment {
            counter: counter_pda,
            authority: payer.pubkey(),
        }
        .to_account_metas(None),
    );
    let sig = send_ix(&client, ix, &payer);
    println!("increment tx: {sig}");
    println!("Explorer: https://explorer.solana.com/tx/{sig}?cluster=devnet");

    let account = client
        .get_account(&counter_pda)
        .expect("counter account not found");
    let mut data: &[u8] = &account.data;
    let state = counter::state::Counter::try_deserialize(&mut data).unwrap();
    println!("Counter value after increment: {}", state.count);
}

fn send_ix(
    client: &RpcClient,
    ix: Instruction,
    payer: &solana_keypair::Keypair,
) -> solana_signature::Signature {
    let blockhash = client.get_latest_blockhash().expect("failed to get blockhash");
    let msg = Message::new_with_blockhash(&[ix], Some(&payer.pubkey()), &blockhash);
    let tx = VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[payer])
        .expect("failed to sign transaction");
    client
        .send_and_confirm_transaction(&tx)
        .expect("transaction failed")
}

fn shellexpand_home(path: &str) -> String {
    if let Some(rest) = path.strip_prefix("~/") {
        let home = std::env::var("HOME").expect("HOME not set");
        format!("{home}/{rest}")
    } else {
        path.to_string()
    }
}
