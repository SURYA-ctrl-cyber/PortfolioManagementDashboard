#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Symbol, String, Address, symbol_short};

// Structure to track individual asset holdings
#[contracttype]
#[derive(Clone)]
pub struct Asset {
    pub asset_name: String,
    pub asset_code: String,
    pub amount: i128,
    pub purchase_price: i128,
    pub timestamp: u64,
}

// Structure to track portfolio summary statistics
#[contracttype]
#[derive(Clone)]
pub struct PortfolioSummary {
    pub total_assets: u64,
    pub total_value: i128,
    pub last_updated: u64,
}

// Mapping user address to their portfolio summary
#[contracttype]
pub enum PortfolioBook {
    Summary(Address),
    Asset(Address, u64), // (user_address, asset_id)
}

// Counter for asset IDs per user
const ASSET_COUNTER: Symbol = symbol_short!("A_COUNT");

#[contract]
pub struct PortfolioContract;

#[contractimpl]
impl PortfolioContract {
    
    // Function 1: Add a new asset to user's portfolio
    pub fn add_asset(
        env: Env, 
        user: Address, 
        asset_name: String, 
        asset_code: String, 
        amount: i128, 
        purchase_price: i128
    ) -> u64 {
        user.require_auth();
        
        // Get current asset count for this user
        let count_key = (ASSET_COUNTER, user.clone());
        let mut asset_count: u64 = env.storage().persistent().get(&count_key).unwrap_or(0);
        asset_count += 1;
        
        let timestamp = env.ledger().timestamp();
        
        // Create new asset entry
        let new_asset = Asset {
            asset_name,
            asset_code,
            amount,
            purchase_price,
            timestamp,
        };
        
        // Store the asset
        let asset_key = PortfolioBook::Asset(user.clone(), asset_count);
        env.storage().persistent().set(&asset_key, &new_asset);
        
        // Update asset counter
        env.storage().persistent().set(&count_key, &asset_count);
        
        // Update portfolio summary
        Self::update_portfolio_summary(env.clone(), user.clone(), amount * purchase_price, 1);
        
        env.storage().persistent().extend_ttl(&asset_key, 5000, 5000);
        env.storage().persistent().extend_ttl(&count_key, 5000, 5000);
        
        log!(&env, "Asset added successfully with ID: {}", asset_count);
        asset_count
    }
    
    // Function 2: View a specific asset in portfolio
    pub fn view_asset(env: Env, user: Address, asset_id: u64) -> Asset {
        let asset_key = PortfolioBook::Asset(user, asset_id);
        
        env.storage().persistent().get(&asset_key).unwrap_or(Asset {
            asset_name: String::from_str(&env, "Not_Found"),
            asset_code: String::from_str(&env, "N/A"),
            amount: 0,
            purchase_price: 0,
            timestamp: 0,
        })
    }
    
    // Function 3: View portfolio summary
    pub fn view_portfolio_summary(env: Env, user: Address) -> PortfolioSummary {
        let summary_key = PortfolioBook::Summary(user);
        
        env.storage().persistent().get(&summary_key).unwrap_or(PortfolioSummary {
            total_assets: 0,
            total_value: 0,
            last_updated: 0,
        })
    }
    
    // Function 4: Update asset amount (buy more or sell)
    pub fn update_asset_amount(
        env: Env, 
        user: Address, 
        asset_id: u64, 
        new_amount: i128
    ) {
        user.require_auth();
        
        let asset_key = PortfolioBook::Asset(user.clone(), asset_id);
        let mut asset = Self::view_asset(env.clone(), user.clone(), asset_id);
        
        // Ensure asset exists
        if asset.amount == 0 && asset.timestamp == 0 {
            log!(&env, "Asset not found!");
            panic!("Asset does not exist");
        }
        
        let old_value = asset.amount * asset.purchase_price;
        
        // Update asset amount
        asset.amount = new_amount;
        asset.timestamp = env.ledger().timestamp();
        
        let new_value = asset.amount * asset.purchase_price;
        let value_difference = new_value - old_value;
        
        // Store updated asset
        env.storage().persistent().set(&asset_key, &asset);
        
        // Update portfolio summary
        Self::update_portfolio_summary(env.clone(), user.clone(), value_difference, 0);
        
        env.storage().persistent().extend_ttl(&asset_key, 5000, 5000);
        
        log!(&env, "Asset amount updated for ID: {}", asset_id);
    }
    
    // Internal helper function to update portfolio summary
    fn update_portfolio_summary(env: Env, user: Address, value_change: i128, asset_count_change: i64) {
        let summary_key = PortfolioBook::Summary(user);
        let mut summary = Self::view_portfolio_summary(env.clone(), user);
        
        summary.total_value += value_change;
        summary.total_assets = (summary.total_assets as i64 + asset_count_change) as u64;
        summary.last_updated = env.ledger().timestamp();
        
        env.storage().persistent().set(&summary_key, &summary);
        env.storage().persistent().extend_ttl(&summary_key, 5000, 5000);
    }
}

#[cfg(test)]
mod test;