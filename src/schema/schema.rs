use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub from: String,
    pub to: String,
    pub amount: u64,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    pub index: u64,
    pub previous_hash: String,
    pub transactions: Vec<Transaction>,
    pub timestamp: u64,
    pub hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SmartContract {
    pub balances: HashMap<String, u64>, // Address -> Balance
    pub transactions: Vec<Transaction>,
    pub blockchain: Vec<Block>,
}

impl SmartContract {
    pub fn new() -> Self {
        SmartContract {
            balances: HashMap::new(),
            transactions: Vec::new(),
            blockchain: Vec::new(),
        }
    }

    pub fn mint(&mut self, address: String, amount: u64) {
        let balance = self.balances.entry(address.clone()).or_insert(0);
        *balance += amount;
        println!("Mint {} token for {}", amount, address);
    }

    pub fn transfer(&mut self, from: String, to: String, amount: u64) -> Result<String, String> {
        let from_balance = self.balances.get(&from).copied().unwrap_or(0);
        if from_balance < amount {
            return Err(format!(
                "Not enough balance: {}, needed: {}",
                from_balance, amount
            ));
        }

        self.balances.insert(from.clone(), from_balance - amount);

        let to_balance = self.balances.entry(to.clone()).or_insert(0);
        *to_balance += amount;

        let tx = Transaction {
            from: from.clone(),
            to: to.clone(),
            amount,
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        };

        self.transactions.push(tx.clone());

        let tx_hash = format!(
            "{:x}",
            Sha256::digest(serde_json::to_string(&tx).unwrap().as_bytes())
        );
        println!("Transfer {} token from {} to {}", amount, from, to);
        println!("  Transaction Hash: {}", &tx_hash[..16]);

        Ok(tx_hash)
    }

    pub fn balance_of(&self, address: &str) -> u64 {
        self.balances.get(address).copied().unwrap_or(0)
    }

    pub fn create_block(&mut self) {
        let previous_hash = if self.blockchain.is_empty() {
            "0".to_string()
        } else {
            self.blockchain.last().unwrap().hash.clone()
        };

        let block_data = serde_json::json!({
            "index": self.blockchain.len(),
            "transactions": self.transactions,
            "timestamp": std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
        });

        let hash = format!("{:x}", Sha256::digest(block_data.to_string().as_bytes()));

        let block = Block {
            index: self.blockchain.len() as u64,
            previous_hash,
            transactions: self.transactions.clone(),
            timestamp: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs(),
            hash: hash.clone(),
        };

        self.blockchain.push(block);
        self.transactions.clear();
        println!(
            "Block #{} added (Hash: {})",
            self.blockchain.len() - 1,
            &hash[..16]
        );
    }

    pub fn get_transactions(&self) -> Vec<Transaction> {
        self.transactions.clone()
    }

    pub fn get_blockchain(&self) -> &Vec<Block> {
        &self.blockchain
    }

    pub fn get_all_transaction_history(&self) -> Vec<Transaction> {
        let mut history = Vec::new();

        for block in &self.blockchain {
            history.extend(block.transactions.clone());
        }

        history.extend(self.transactions.clone());

        history
    }
}
