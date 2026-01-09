use alloy::primitives::Address;
use alloy::providers::ProviderBuilder;
use alloy::sol;
use std::error::Error;

sol! {
    #[sol(rpc)]
    contract USDC {
        function name() view public returns (string memory);
        function symbol() view public returns (string memory);
        function totalSupply() view public returns (uint256);
    }
}

pub async fn task_5() -> Result<(), Box<dyn Error>> {
    let rpc_url = "https://arbitrum-sepolia-rpc.publicnode.com".parse()?;
    let provider = ProviderBuilder::new().connect_http(rpc_url);

    // USDC代币合约
    let contract_address: Address = "0xc30b1e2780F24855045BFD21820a78b720D728Af".parse()?;
    // 实例化合约
    let contract = USDC::new(contract_address, provider);
    let name = contract.name().call().await?;
    println!("name of the contract: {}", name);
    let symbol = contract.symbol().call().await?;
    println!("symbol of the contract: {}", symbol);
    let total_supply = contract.totalSupply().call().await?;
    println!("total supply of the contract: {}", total_supply);
    Ok(())
}

#[tokio::test]
async fn test_task_5() -> Result<(), Box<dyn Error>> {
    task_5().await
}
