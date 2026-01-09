use alloy::network::TransactionBuilder;
use alloy::primitives::utils::{format_ether, parse_ether};
use alloy::primitives::{Address, U256};
use alloy::signers::local::PrivateKeySigner;
use alloy::{
    providers::{Provider, ProviderBuilder},
    rpc::types::TransactionRequest,
};
use eyre::{Result, eyre};
use std::env;

pub async fn task_4() -> Result<()> {
    // 1. 从环境变量读取私钥和目标地址
    let private_key =
        env::var("ARB_PRIVATE_KEY").map_err(|e| eyre!("Failed to read ARB_PRIVATE_KEY: {}", e))?;
    let another_address_str = env::var("ANOTHER_ARB_ADDRESS")
        .map_err(|e| eyre!("Failed to read ANOTHER_ARB_ADDRESS: {}", e))?;

    // 2. 初始化钱包和签名客户端
    let signer: PrivateKeySigner = private_key
        .parse()
        .map_err(|e| eyre!("Invalid private key: {}", e))?;
    let from_address = signer.address();

    let provider = ProviderBuilder::new()
        .wallet(signer)
        .connect("https://arbitrum-sepolia-rpc.publicnode.com")
        .await?;

    // 3. 准备转账参数
    let to_address: Address = another_address_str
        .parse()
        .map_err(|e| eyre!("Invalid target address: {}", e))?;

    println!("From Address: {from_address}");
    println!("To Address: {to_address}");

    // 4. 检查余额
    let balance = provider.get_balance(from_address).await?;
    let value = parse_ether("0.0001")?;
    if balance < value {
        return Err(eyre!(
            "Insufficient balance: have {}, need {}",
            balance,
            value
        ));
    }
    println!("Balance: {} ETH", format_ether(balance));

    // Gas 费设置
    let gas_price = provider.get_gas_price().await?;
    let max_priority_fee = U256::from(1_000_000_000u64); // 1 Gwei
    let max_fee = U256::from(gas_price) + max_priority_fee;

    println!("Gas Price: {} wei", gas_price);
    println!("Max Priority Fee: {} wei", max_priority_fee);
    println!("Max Fee: {} wei", max_fee);

    // 交易签名与发送
    let tx = TransactionRequest::default()
        .with_to(to_address)
        .with_value(value)
        .with_max_fee_per_gas(max_fee.to::<u128>())
        .with_max_priority_fee_per_gas(max_priority_fee.to::<u128>());

    // 交易哈希获取
    let tx_hash = provider.send_transaction(tx).await?.watch().await?;
    println!("Sent transaction: {tx_hash}");
    Ok(())
}

#[tokio::test]
async fn test_task_4() -> Result<()> {
    task_4().await
}
