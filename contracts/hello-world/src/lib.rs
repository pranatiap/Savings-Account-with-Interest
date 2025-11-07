#![allow(non_snake_case)]
#![no_std]
use soroban_sdk::{contract, contracttype, contractimpl, log, Env, Address, symbol_short, Symbol};

// Structure to store individual account details
#[contracttype]
#[derive(Clone)]
pub struct Account {
    pub owner: Address,
    pub balance: i128,
    pub deposit_time: u64,
    pub interest_rate: u64, // Annual interest rate in basis points (e.g., 500 = 5%)
}

// Key for storing total deposits
const TOTAL_DEPOSITS: Symbol = symbol_short!("TOT_DEP");

// Mapping user address to their account
#[contracttype]
pub enum AccountBook {
    UserAccount(Address)
}

#[contract]
pub struct SavingsContract;

#[contractimpl]
impl SavingsContract {
    
    /// Deposit tokens into the savings account
    /// Returns the new balance
    pub fn deposit(env: Env, user: Address, amount: i128) -> i128 {
        user.require_auth();
        
        if amount <= 0 {
            log!(&env, "Deposit amount must be positive");
            panic!("Invalid deposit amount");
        }
        
        let mut account = Self::get_account(env.clone(), user.clone());
        let current_time = env.ledger().timestamp();
        
        // Calculate and add interest before new deposit
        if account.balance > 0 {
            let interest = Self::calculate_interest(
                env.clone(),
                account.balance,
                account.interest_rate,
                account.deposit_time,
                current_time
            );
            account.balance += interest;
        }
        
        // Update account details
        account.owner = user.clone();
        account.balance += amount;
        account.deposit_time = current_time;
        account.interest_rate = 500; // 5% annual interest rate
        
        // Update total deposits
        let mut total: i128 = env.storage().instance().get(&TOTAL_DEPOSITS).unwrap_or(0);
        total += amount;
        env.storage().instance().set(&TOTAL_DEPOSITS, &total);
        
        // Store updated account
        env.storage().instance().set(&AccountBook::UserAccount(user.clone()), &account);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Deposit successful. New balance: {}", account.balance);
        account.balance
    }
    
    /// Withdraw tokens from savings account with accrued interest
    /// Returns the withdrawn amount including interest
    pub fn withdraw(env: Env, user: Address, amount: i128) -> i128 {
        user.require_auth();
        
        let mut account = Self::get_account(env.clone(), user.clone());
        
        if account.balance == 0 {
            log!(&env, "No balance to withdraw");
            panic!("No balance available");
        }
        
        let current_time = env.ledger().timestamp();
        
        // Calculate interest
        let interest = Self::calculate_interest(
            env.clone(),
            account.balance,
            account.interest_rate,
            account.deposit_time,
            current_time
        );
        
        let total_available = account.balance + interest;
        
        if amount > total_available {
            log!(&env, "Insufficient balance");
            panic!("Insufficient balance");
        }
        
        // Update account
        account.balance = total_available - amount;
        account.deposit_time = current_time;
        
        // Update total deposits
        let mut total: i128 = env.storage().instance().get(&TOTAL_DEPOSITS).unwrap_or(0);
        total -= amount;
        env.storage().instance().set(&TOTAL_DEPOSITS, &total);
        
        // Store updated account
        env.storage().instance().set(&AccountBook::UserAccount(user.clone()), &account);
        env.storage().instance().extend_ttl(5000, 5000);
        
        log!(&env, "Withdrawal successful. Amount: {}", amount);
        amount
    }
    
    /// View account balance with accrued interest
    pub fn view_balance(env: Env, user: Address) -> i128 {
        let account = Self::get_account(env.clone(), user.clone());
        
        if account.balance == 0 {
            return 0;
        }
        
        let current_time = env.ledger().timestamp();
        let interest = Self::calculate_interest(
            env.clone(),
            account.balance,
            account.interest_rate,
            account.deposit_time,
            current_time
        );
        
        account.balance + interest
    }
    
    /// View total deposits in the platform
    pub fn view_total_deposits(env: Env) -> i128 {
        env.storage().instance().get(&TOTAL_DEPOSITS).unwrap_or(0)
    }
    
    // Helper function to get account details
    fn get_account(env: Env, user: Address) -> Account {
        let key = AccountBook::UserAccount(user.clone());
        env.storage().instance().get(&key).unwrap_or(Account {
            owner: user,
            balance: 0,
            deposit_time: 0,
            interest_rate: 500,
        })
    }
    
    // Helper function to calculate interest
    fn calculate_interest(
        env: Env,
        principal: i128,
        rate: u64,
        start_time: u64,
        end_time: u64
    ) -> i128 {
        if start_time == 0 || end_time <= start_time {
            return 0;
        }
        
        let time_elapsed = end_time - start_time;
        let seconds_per_year: u64 = 31536000; // 365 days
        
        // Interest = Principal * Rate * Time / (10000 * seconds_per_year)
        // Rate is in basis points (500 = 5%)
        let interest = (principal * (rate as i128) * (time_elapsed as i128)) 
            / ((10000 * seconds_per_year) as i128);
        
        log!(&env, "Interest calculated: {}", interest);
        interest
    }
}

#[cfg(test)]
mod test;