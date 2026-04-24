# Project Title

Book Publishing – A Soroban Smart Contract for Author Royalties on Stellar

## Project Vision

This project demonstrates a **book publishing royalty system** on Stellar using Soroban smart contracts. It provides:
- How to write a Soroban smart contract in Rust
- How to manage persistent storage for book records and purchases
- How to handle author royalties and reader purchases on-chain
- How to deploy and interact with contracts on Stellar Testnet

The goal is to provide a working example that authors and readers can use for royalty management on Stellar.

---

## Description

A Soroban smart contract that enables authors to register books with royalty percentages, readers to purchase books (simulated on-chain), and authors to claim their royalties. All transactions are transparent and stored permanently on the Stellar blockchain.

---

## Features

### 1. Book Registration
- Authors can register books with a unique book ID, title, and royalty percentage
- On-chain tracking of all registered books
- Royalty percentage is set at registration and immutable

### 2. Simulated Book Purchase
- Readers can "purchase" books (simulated on-chain purchase record)
- Each purchase increments total sales count for the book
- Purchase records stored permanently on blockchain

### 3. Royalty Claims
- Authors can claim accumulated royalties based on sales
- Royalties are calculated from total sales and royalty percentage
- Tracks royalties claimed to prevent double-claiming

### 4. On-chain Transparency
- All book data, sales, and royalty claims are stored permanently
- Anyone can verify book ownership, sales count, and royalty status

### 5. Beginner-Friendly
- Clear, readable Rust code for Soroban
- Minimal, working example for learning

---

## Contract Functions

- **register_book(author, book_id, title, royalty_percent)** – Register a new book
- **purchase_book(book_id, reader)** – Record a book purchase
- **claim_royalties(book_id)** – Claim royalties for a book
- **get_book(book_id)** – Get book details (author, title, royalty_percent, total_sales, royalties_claimed)

---

## Contract

- **Network**: Stellar Testnet
- **Claim Amount**: 1 XLM (1,000,000 stroops)
- **Limit**: 1 claim per address (tracked on-chain)
- **Contract ID**: [CD3BADPYYORFTFJ6RS3JBNCS5RLI7GV5HI3YZ7KWQXRQ533CYJ27R5XQ](https://stellar.expert/explorer/testnet/tx/3566329473c180d928bae21495d431039bc2511990b3f34b43b2a14a00916bd9)

![screenshot](https://i.ibb.co/B2H19xPr/image.png)

---

## Future Scopes

### 1. Real Payment Integration
- Integrate with Stellar's payment channels for actual XLM transfers
- Add escrow for author royalties

### 2. Dynamic Royalty Rates
- Allow authors to modify royalty percentages (with time locks)
- Add tiered royalty rates based on total sales

### 3. Author Profiles
- Add author profiles with multiple books
- Track author earnings across all books

### 4. Reader UI
- Build a simple frontend for readers to browse and purchase books
- Add book metadata (description, cover image hash)

### 5. Review System
- Allow readers to submit on-chain book reviews
- Build reputation system for authors

### 6. Marketplace
- Expand to a full book marketplace with listing fees
- Add featured book promotions

---

## Profile

- **Name:** hatdong359
