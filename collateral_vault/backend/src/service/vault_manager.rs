use solana_client::rpc_client::RpcClient;
use solana_sdk::pubkey::Pubkey;
use solana_sdk::signature::Keypair;
use std::str::FromStr;

pub struct VaultManager {
    rpc_client: RpcClient,
    program_id: Pubkey,
    payer: Keypair,
}

impl VaultManager {
    pub fn new(rpc_url: &str, program_id: &str, payer_keypair: Keypair) -> Self {
        let rpc_client = RpcClient::new(rpc_url.to_string());
        let program_id = Pubkey::from_str(program_id).unwrap();
        Self {
            rpc_client,
            program_id,
            payer: payer_keypair,
        }
    }

    pub fn get_vault_address(&self, user: &Pubkey) -> Pubkey {
        let (vault_pda, _) = Pubkey::find_program_address(
            &[b"vault", user.as_ref()],
            &self.program_id,
        );
        vault_pda
    }
}
