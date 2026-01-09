use alloy::primitives::U256;
use alloy::primitives::utils::format_ether;
use alloy::providers::{Provider, ProviderBuilder};
use std::error::Error;

// task 3: 计算 arbitrum gas 费用
pub async fn task_3() -> Result<(), Box<dyn Error>> {
    // Gas Fee = Gas Price × Gas Limit
    // Arbitrum Sepolia RPC
    let rpc_url = "https://arbitrum-sepolia-rpc.publicnode.com".parse()?;
    let provider = ProviderBuilder::new().connect_http(rpc_url);
    // 动态获取当前 Gas Price - 单位：wei
    let gas_price = provider.get_gas_price().await?;
    println!("Current Gas Price: {} wei", gas_price);
    // 基础 ETH 转账 Gas Limit（行业通用值）
    let gas_limit: U256 = U256::from(21_000u64);
    // 3计算 Gas 费用
    let gas_fee_wei = U256::from(gas_price) * gas_limit;
    let gas_fee_eth = format_ether(gas_fee_wei);
    println!("Gas Limit (transfer): {}", gas_limit);
    println!("Estimated Gas Fee: {} wei", gas_fee_wei);
    println!("Estimated Gas Fee: {} ETH", gas_fee_eth);
    Ok(())
}

#[tokio::test]
async fn test_task_3() -> Result<(), Box<dyn Error>> {
    task_3().await
}
