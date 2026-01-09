# arbitrum-rust-colearning-yivue88

> HackQuest X Arbitrum 共学主页 -
> https://moonshotcommons.notion.site/HackQuest-X-Arbitrum-2d6e74465ed580e78be5e703b9f4a408?p=2d6e74465ed5800db592cc2d292cdb94&pm=s

## Task-1: Hello Web3 - 环境搭建与基础链上连接

### 水龙头

- 方法一：从 https://cloud.google.com/application/web3/faucet/ethereum 领取 0.05
  Sepolia ETH，再从 https://portal.arbitrum.io/bridge 跨链体桥转到 Sepolia
  Arbitrum
- 方法二：从 https://www.hackquest.io/zh-cn/faucets/421614 直接领取 0.00151
  Sepolia Arbitrum ETH ![领水](images/task1-faucets.png)
  ![钱包](images/task1-arb.png)

### 新建项目，导入依赖：

- cargo new hello_alloy
- cd hello_alloy
- cargo add alloy
- cargo add tokio --features full
- cargo add eyre
- 查找 RPC 节点：https://chainlist.org/chain/421614

![task1-code-result](images/task1-code-result.png)

## Task-2: 查询 Arbitrum 测试网地址余额

```shell
export MY_ARB_ADDRESS="0x......" # linux bash
set MY_ARB_ADDRESS=0x...... # windows cmd
```

![task2-balance](images/task2-balance.png)

## Task-3: 计算 Arbitrum 转账 Gas 费用

Gas Fee = Gas Price × Gas Limit

- Gas Price：通过 alloy 从 RPC 动态获取
- Gas Limit：ETH 基础转账行业通用值 → 21000

![task3-gas](images/task3-gas.png)

## Task-4: 编写并执行测试币转账脚本

```shell
export ARB_PRIVATE_KEY="......"
export ANOTHER_ARB_ADDRESS="0x......"
```

![task4-transfer](images/task4-transfer.png)

![task4-arbiscan](images/task4-arbiscan.png)

## Task-5: 调用 Arbitrum 上的简单合约

合约地址 -
https://sepolia.arbiscan.io/address/0xc30b1e2780f24855045bfd21820a78b720d728af#code

![task5-code-result](images/task5-code-result.png)
