#![no_std]
use soroban_sdk::{contract, contractimpl, Address, Env, Map, String};

#[contract]
pub struct BookPublishing;

#[contractimpl]
impl BookPublishing {
    /// Initialize the contract
    pub fn init(env: Env) {
        if env.storage().instance().get::<_, bool>(&"initialized").is_some() {
            panic!("Already initialized");
        }
        env.storage().instance().set(&"initialized", &true);
    }

    /// Register a new book.
    /// Tuple: (author, title, royalty_percent, total_sales, royalties_claimed)
    pub fn register_book(
        env: Env,
        author: Address,
        book_id: u64,
        title: String,
        royalty_percent: u64,
    ) {
        author.require_auth();

        let mut books: Map<u64, (Address, String, u64, u64, u64)> = env
            .storage()
            .instance()
            .get(&"books")
            .unwrap_or(Map::new(&env));

        if books.contains_key(book_id) {
            panic!("Book already registered");
        }

        books.set(book_id, (author, title, royalty_percent, 0u64, 0u64));
        env.storage().instance().set(&"books", &books);
    }

    /// Simulated book purchase - increments total sales.
    pub fn purchase_book(env: Env, book_id: u64, reader: Address) {
        reader.require_auth();

        let mut books: Map<u64, (Address, String, u64, u64, u64)> = env
            .storage()
            .instance()
            .get(&"books")
            .unwrap_or(Map::new(&env));

        let entry = match books.get(book_id) {
            Some(v) => v,
            None => panic!("Book not found"),
        };

        let (author, title, royalty_percent, total_sales, royalties_claimed) = entry;
        books.set(book_id, (author, title, royalty_percent, total_sales + 1, royalties_claimed));
        env.storage().instance().set(&"books", &books);
    }

    /// Claim royalties for a book.
    pub fn claim_royalties(env: Env, book_id: u64) {
        let mut books: Map<u64, (Address, String, u64, u64, u64)> = env
            .storage()
            .instance()
            .get(&"books")
            .unwrap_or(Map::new(&env));

        let entry = match books.get(book_id) {
            Some(v) => v,
            None => panic!("Book not found"),
        };

        let (author, title, royalty_percent, total_sales, royalties_claimed) = entry;

        let total_royalties = total_sales.saturating_mul(royalty_percent);
        let unclaimed = total_royalties.saturating_sub(royalties_claimed);

        if unclaimed == 0 {
            panic!("No royalties to claim");
        }

        books.set(book_id, (author, title, royalty_percent, total_sales, total_royalties));
        env.storage().instance().set(&"books", &books);
    }

    /// Get book details.
    /// Returns: (author, title, royalty_percent, total_sales, royalties_claimed)
    pub fn get_book(env: Env, book_id: u64) -> (Address, String, u64, u64, u64) {
        let books: Map<u64, (Address, String, u64, u64, u64)> = env
            .storage()
            .instance()
            .get(&"books")
            .unwrap_or(Map::new(&env));

        match books.get(book_id) {
            Some(v) => v,
            None => panic!("Book not found"),
        }
    }
}
