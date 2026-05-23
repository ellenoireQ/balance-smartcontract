use crate::schema::schema::SmartContract;
use clap::Parser;
use fake::faker::name::raw::*;
use fake::locales::*;
use fake::Fake;
mod schema;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    /// To >>
    #[arg(short, long)]
    to: String,

    /// Amount
    #[arg(short, long)]
    amount: u64,
}

fn main() {
    let args = Args::parse();
    let name: String = Name(EN).fake();

    println!(" Smart Contract: Token Transfer System\n");

    let mut contract = SmartContract::new();

    println!("=== Step 1: Mint Token ===");
    contract.mint(name.to_string(), 50000000000);
    contract.create_block();

    for _ in 0..=7 {
        match contract.transfer(name.to_string(), args.to.to_string(), args.amount) {
            Ok(_) => {}
            Err(e) => println!("{}", e),
        }
        contract.create_block();
    }

    println!("\n=== Final Balances ===");
    println!("{}: {} token", name, contract.balance_of(name.as_str()));

    for block in contract.get_blockchain() {
        let id = block.previous_hash.len();
        println!("\nBlock #{}:", block.index);
        println!("  Previous Hash: {}...", &block.previous_hash[..id]);

        println!("  Hash: {}...", &block.hash[..16]);
        println!("  Transactions: {}", block.transactions.len());
    }

    println!("{:?}", contract.get_all_transaction_history());
}
