# Savings Account with Interest

## Project Description

A decentralized finance (DeFi) savings platform built on the Stellar blockchain using Soroban smart contracts. This platform enables users to deposit their Stellar assets into savings accounts and earn competitive interest rates through automated liquidity provision mechanisms. The smart contract handles deposits, withdrawals, and automatic interest calculation based on the time funds remain deposited.

## Project Vision

Our vision is to democratize access to interest-bearing savings accounts by leveraging blockchain technology and DeFi protocols. Traditional banking systems often require minimum balances, charge fees, and offer low interest rates. This platform aims to:

- Provide transparent, algorithmic interest rates accessible to everyone
- Enable instant deposits and withdrawals without intermediaries
- Offer competitive returns through decentralized liquidity provision
- Create a trustless, permissionless savings infrastructure on Stellar
- Empower users with complete control over their assets while earning passive income

By building on Stellar's fast and low-cost network, we make DeFi savings accessible to users globally, regardless of their location or account size.

## Key Features

### 1. **Interest-Bearing Deposits**
   - Earn automatic interest on deposited assets
   - Interest calculated based on time-weighted deposits
   - Transparent interest rate mechanism (configurable in basis points)

### 2. **Flexible Deposits & Withdrawals**
   - Deposit any amount at any time
   - Withdraw funds instantly without lock-up periods
   - Interest is automatically calculated and added before each transaction

### 3. **Real-Time Interest Calculation**
   - Interest accrues continuously based on elapsed time
   - Automatic compounding when viewing account or making transactions
   - Precise calculation using timestamp-based logic

### 4. **Account Transparency**
   - View complete account details including current balance
   - Track total interest earned over the account lifetime
   - Real-time balance updates with pending interest

### 5. **Secure & Decentralized**
   - Built on Soroban smart contracts ensuring trustless operation
   - User authentication required for all transactions
   - No intermediaries or custodians

## Future Scope

### Short-term Enhancements
- **Multiple Asset Support**: Enable savings accounts for different Stellar assets (USDC, XLM, etc.)
- **Tiered Interest Rates**: Implement dynamic rates based on deposit amounts or lock-up periods
- **Emergency Withdrawal**: Add penalty-free emergency withdrawal options
- **Admin Dashboard**: Create interface for interest rate adjustments and protocol monitoring

### Medium-term Development
- **Liquidity Pool Integration**: Connect with Stellar DEX liquidity pools for actual yield generation
- **Compound Interest Options**: Allow users to choose between simple and compound interest
- **Referral Program**: Implement rewards for user referrals
- **Staking Mechanisms**: Add staking tiers for enhanced interest rates
- **Mobile Wallet Integration**: Seamless connection with popular Stellar wallets

### Long-term Vision
- **Cross-Chain Compatibility**: Bridge assets from other blockchains to earn interest
- **Algorithmic Interest Rates**: Dynamic rates based on protocol utilization and market conditions
- **Governance Token**: Launch DAO governance for community-driven protocol decisions
- **Insurance Mechanisms**: Partner with DeFi insurance protocols for deposit protection
- **Institutional Products**: Develop treasury management solutions for businesses
- **Lending Integration**: Allow users to collateralize deposits for loans
- **Yield Optimization**: Auto-routing deposits to highest-yielding opportunities

### Advanced Features
- **NFT Receipts**: Issue NFTs representing deposit positions
- **Automated Strategies**: Smart rebalancing and yield farming integration
- **Social Savings**: Group savings accounts and collective interest sharing
- **Regulatory Compliance**: KYC/AML integration for institutional adoption
- **Analytics Dashboard**: Comprehensive portfolio tracking and performance metrics

---

## Technical Specifications

**Blockchain**: Stellar Network  
**Smart Contract Platform**: Soroban  
**Language**: Rust  
**Interest Calculation**: Time-weighted based on seconds elapsed  
**Storage**: Persistent instance storage with TTL management

## Getting Started

### Prerequisites
- Rust toolchain
- Soroban CLI
- Stellar account for deployment

### Installation
```bash
# Install Soroban CLI
cargo install --locked soroban-cli

# Build the contract
soroban contract build

# Deploy to network
soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/savings_contract.wasm \
  --network testnet
```

### Usage Example
```rust
// Initialize contract with 5% annual interest (500 basis points)
contract.initialize(500);

// Deposit 1000 units
contract.deposit(user_address, 1000);

// Check account after some time
let account = contract.view_account(user_address);

// Withdraw with interest
contract.withdraw(user_address, account.balance);
```

## Contributing

We welcome contributions! Please submit pull requests or open issues for bugs, features, or improvements.

## License

This project is licensed under the MIT License.

## Contact

For questions or support, please reach out through our community channels or open an issue on GitHub.

## Contract Details
Contract ID: CDQ7Q743CEDQXL2SNEEN33WPAXSYV5HLYT2QGJNNBJA44KRPPCZGOFW4
![alt text](image.png)