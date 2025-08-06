//! Demonstrates writing to a contract by depositing ETH to the WETH contract.
use alloy::signers::local::LocalSigner;
use alloy::{primitives::address, providers::ProviderBuilder, sol};
use std::error::Error;
use alloy::primitives::U256;
use alloy::primitives::utils::Unit;

sol! {
    #[sol(rpc)]
    contract Storage {
        function store(uint256) public;
        function retrieve() public view returns (uint256);
    }
}

sol! {
    #[sol(rpc)]
    contract WETH9 {
        function deposit() public payable;
        function balanceOf(address) public view returns (uint256);
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    // signer
    let password = "foobarfoobar";
    let keystore_file_path = "/Users/christophe/Documents/Code/ethereum/first_contract/keystore/UTC--2025-08-04T13-56-52.023896000Z--4e7939388e65174a59f16a51f60e278012d3efed";
    let signer = LocalSigner::decrypt_keystore(keystore_file_path, password)?;

    let provider = ProviderBuilder::new()
        .wallet(signer)
        .connect("http://127.0.0.1:8545")
        .await?;

    let contr = address!("7f2489d623D1f6dC097B346905Fe5625c0d888AA");
    let contr = Storage::new(contr, provider);

    // Prepare deposit transaction.
    // let amt = Unit::ETHER.wei().saturating_mul(U256::from(100));
    // let deposit = contr.store(1234.try_into().unwrap()).send().await?;
    //

    let value = contr.retrieve().call().await?;
    println!("{}", value);

    // Send the transaction and wait for it to be included.
    // let deposit_tx = deposit.send().await?;
    // let receipt = deposit_tx.get_receipt().await?;
    // let weth = address!("0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2");
    // let weth = WETH9::new(weth, provider);
    // // Prepare a transaction request to send 100 ETH to Alice
    // let alice = address!("0x4e7939388e65174a59f16a51f60e278012d3efed");
    // let value = Unit::ETHER.wei().saturating_mul(U256::from(1));
    // let tx = TransactionRequest::default()
    //     .with_to(alice)
    //     .with_value(value);
    //
    // // Send the transaction and wait for the broadcast
    // let pending_tx = provider.send_transaction(tx).await?;
    // println!("Pending transaction... {}", pending_tx.tx_hash());
    //
    // // Wait for the transaction to be included and get the receipt
    // let receipt = pending_tx.get_receipt().await?;
    // println!(
    //     "Transaction included in block {}",
    //     receipt.block_number.expect("Failed to get block number")
    // );

    // println!("Transferred {:.5} ETH to {alice}", format_ether(value));
    // Create a provider.
    // let rpc_url = "http://127.0.0.1:8545".parse()?;
    // let provider = ProviderBuilder::new().on_http(rpc_url);
    //
    // // Get storage slot 0 from the Uniswap V3 USDC-ETH pool on Ethereum mainnet.
    // let pool_address = address!("7f2489d623D1f6dC097B346905Fe5625c0d888AA");
    // let storage_slot = U256::from(0);
    // // The provider calls the RPC at the latest block by default. A block can exlpicitly be set
    // // using `.block()`.
    // let storage = provider.get_storage_at(pool_address, storage_slot).await?;
    //
    // println!("Slot 0: {storage:?}");

    Ok(())
}
