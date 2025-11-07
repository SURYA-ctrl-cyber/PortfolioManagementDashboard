# Portfolio Management Dashboard

## Project Title
**Portfolio Management Dashboard - Stellar Smart Contract**

## Project Description
The Portfolio Management Dashboard is a blockchain-based solution built on the Stellar network using Soroban SDK. This smart contract enables users to track and manage multiple Stellar assets and investments in a decentralized manner. Users can add assets to their portfolio, track holdings, view portfolio summaries, and update asset quantities - all recorded immutably on the blockchain.

The contract provides a transparent and secure way to maintain investment records with features like timestamping, value tracking, and comprehensive portfolio analytics.

## Project Vision
Our vision is to democratize portfolio management by providing a decentralized, transparent, and accessible platform for tracking Stellar assets. We aim to:

- **Empower Individual Investors**: Give users complete control over their portfolio data without relying on centralized intermediaries
- **Ensure Data Integrity**: Leverage blockchain technology to maintain immutable and verifiable investment records
- **Simplify Asset Tracking**: Provide an intuitive interface for managing diverse Stellar-based assets
- **Enable Financial Transparency**: Allow users to maintain clear, auditable records of their investment journey
- **Build Trust**: Create a foundation for decentralized finance (DeFi) applications with verified portfolio data

## Key Features

### 1. **Add Asset**
- Users can add new assets to their portfolio with detailed information
- Records asset name, code, amount, purchase price, and timestamp
- Automatically updates portfolio summary statistics
- Each asset receives a unique identifier for easy tracking

### 2. **View Asset**
- Retrieve detailed information about specific assets in the portfolio
- Access asset name, code, quantity, purchase price, and acquisition date
- Query assets using unique asset IDs

### 3. **View Portfolio Summary**
- Get comprehensive overview of entire portfolio
- Track total number of assets
- Monitor total portfolio value
- View last update timestamp
- Real-time portfolio analytics

### 4. **Update Asset Amount**
- Modify asset quantities to reflect purchases or sales
- Automatically recalculates portfolio value
- Updates timestamps for audit trail
- Maintains historical accuracy

### Additional Technical Features
- **Authentication**: Requires user authorization for all transactions
- **Persistent Storage**: Data stored with extended TTL (Time To Live) for long-term availability
- **Event Logging**: All operations logged for transparency and debugging
- **Error Handling**: Robust validation and panic handling for edge cases

## Future Scope

### Short-term Enhancements
1. **Remove Asset Functionality**: Allow users to completely remove assets from their portfolio
2. **Asset History Tracking**: Maintain transaction history for each asset
3. **Multi-currency Support**: Track assets across different currencies and conversion rates
4. **Portfolio Analytics**: Calculate metrics like ROI, profit/loss, and performance over time

### Medium-term Development
5. **Price Oracle Integration**: Fetch real-time market prices for automatic portfolio valuation
6. **Notification System**: Alert users about significant portfolio changes or milestones
7. **Portfolio Sharing**: Enable users to share portfolio performance with select addresses
8. **Asset Categories**: Organize assets by type (stocks, crypto, bonds, etc.)
9. **Batch Operations**: Support adding or updating multiple assets in a single transaction

### Long-term Vision
10. **DeFi Integration**: Connect with lending protocols, staking platforms, and liquidity pools
11. **Cross-chain Portfolio**: Expand support to assets on multiple blockchain networks
12. **AI-powered Insights**: Provide investment recommendations based on portfolio composition
13. **Social Features**: Create communities where users can discuss strategies (privacy-preserved)
14. **Tax Reporting**: Generate tax documents based on portfolio transactions
15. **Mobile dApp**: Develop native mobile applications for iOS and Android
16. **Automated Rebalancing**: Smart contract-based portfolio rebalancing based on user-defined strategies
17. **NFT Integration**: Track and manage NFT collections within the same dashboard
18. **Governance Token**: Implement platform governance allowing users to vote on features and upgrades

---

## Technical Stack
- **Blockchain**: Stellar Network
- **Smart Contract Framework**: Soroban SDK
- **Language**: Rust
- **Storage**: Persistent on-chain storage

## Getting Started

### Prerequisites
- Rust toolchain
- Soroban CLI
- Stellar account with test tokens (for testnet deployment)

### Installation
```bash
# Install Soroban CLI
cargo install --locked soroban-cli

# Build the contract
soroban contract build

# Deploy to testnet
soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/portfolio_contract.wasm \
  --network testnet
```

### Usage Example
```bash
# Add an asset
soroban contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  -- add_asset \
  --user <USER_ADDRESS> \
  --asset_name "Stellar Lumens" \
  --asset_code "XLM" \
  --amount 1000 \
  --purchase_price 12

# View portfolio summary
soroban contract invoke \
  --id <CONTRACT_ID> \
  --network testnet \
  -- view_portfolio_summary \
  --user <USER_ADDRESS>
```

## License
MIT License - Feel free to use, modify, and distribute

## Contributing
Contributions are welcome! Please submit pull requests or open issues for bugs and feature requests.

## Contact
For questions or support, please open an issue in the repository.

## Contract Details