use alloy::primitives::Address;
use alloy::primitives::utils::format_ether;
use alloy::providers::{Provider, ProviderBuilder};
use std::env;
use std::error::Error;

// task2: 查询自己的余额
pub async fn task_2() -> Result<(), Box<dyn Error>> {
    // arb sepolia rpc
    let rpc_url = "https://arbitrum-sepolia-rpc.publicnode.com".parse()?;
    let provider = ProviderBuilder::new().connect_http(rpc_url);
    // 查询余额
    let address_str: String = env::var("MY_ARB_ADDRESS")?;
    let address: Address = address_str.parse()?;
    let balance_wei = provider.get_balance(address).await?;
    // wei -> ETH
    let balance_eth = format_ether(balance_wei);
    println!("Address: {:?}", address);
    println!("Balance: {} ETH", balance_eth);
    Ok(())
}

#[tokio::test]
async fn test_task_2() -> Result<(), Box<dyn Error>> {
    // 设置环境变量
    unsafe {
        std::env::set_var("MY_ARB_ADDRESS", "0x...");
    }
    task_2().await
}
