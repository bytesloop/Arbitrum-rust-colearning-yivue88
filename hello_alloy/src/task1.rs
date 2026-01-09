use alloy::primitives::Address;
use alloy::providers::{Provider, ProviderBuilder};
use alloy::sol;
use std::error::Error;

sol! {
    #[sol(rpc)]
    contract HelloWorldWeb3 {
        function hello_web3() pure public returns (string memory);
    }
}

// task 1：和链上合约交互
pub async fn task_1() -> Result<(), Box<dyn Error>> {
    let rpc_url = "https://arbitrum-sepolia-rpc.publicnode.com".parse()?;
    let provider = ProviderBuilder::new().connect_http(rpc_url);
    let latest_block = provider.get_block_number().await?;
    println!("latest block: {:?}", latest_block);
    println!("Hello, world, Web3!");

    // 远程部署好的合约
    let contract_address: Address = "0x3f1f78ED98Cd180794f1346F5bD379D5Ec47DE90".parse()?;
    // 实例化合约
    let contract = HelloWorldWeb3::new(contract_address, provider);
    let result = contract.hello_web3().call().await?;
    println!("return of the contract: {}", result);
    Ok(())
}

#[tokio::test]
async fn test_task_1() -> Result<(), Box<dyn Error>> {
    task_1().await
}
