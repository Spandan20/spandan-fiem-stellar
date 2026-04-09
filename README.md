<img width="1350" height="626" alt="2026-04-09_15-17" src="https://github.com/user-attachments/assets/2b02fa97-d5f5-44da-b225-cb39b458ac05" />

# 🌉 Cross-Chain Messaging Bridge (Soroban)
## 📌 Project Description

This project is a **Cross-Chain Messaging Bridge Smart Contract** built using **Soroban (Stellar Smart Contracts in Rust)**.

It enables the **submission, storage, and verification of messages originating from external blockchains**, forming the foundation for cross-chain interoperability on the Stellar network.

The contract is designed as a **lightweight, extensible primitive** that can later evolve into a full cross-chain bridge with validators, relayers, and cryptographic proof verification.

---

## ⚙️ What It Does

This smart contract allows users or off-chain relayers to:

* Submit a message from another blockchain
* Store the message on-chain using a transaction hash as a unique identifier
* Verify whether a message has already been submitted
* Retrieve stored message payloads

Each message acts as a **proof of an event that occurred on another chain**, enabling trust-minimized communication between networks.

---

## ✨ Features

### 🔐 Replay Protection

* Prevents duplicate message submissions using unique transaction hashes

### 🌐 Cross-Chain Ready

* Supports messages from any external blockchain via `source_chain` identifier

### 📦 Persistent Storage

* Stores message payloads securely in Soroban contract storage

### 🔎 On-Chain Verification

* Allows anyone to verify if a message exists using its transaction hash

### 📢 Structured Events (Modern Soroban)

* Emits typed events using `#[contractevent]` for easy indexing and tracking

### ⚡ Lightweight & Gas Efficient

* Uses minimal storage and simple data structures for efficiency

---

## 🧱 Contract Architecture

### Core Functions

#### `submit_message`

Stores a new cross-chain message.

**Inputs:**

* `source_chain`: Identifier of the origin chain
* `tx_hash`: Unique transaction hash (32 bytes)
* `payload`: Message content

**Behavior:**

* Rejects duplicate submissions
* Stores payload mapped to transaction hash
* Emits `MessageSubmitted` event

---

#### `verify_message`

Checks whether a message exists.

**Input:**

* `tx_hash`

**Returns:**

* `true` if message exists
* `false` otherwise

---

#### `get_message`

Retrieves stored message payload.

**Input:**

* `tx_hash`

**Returns:**

* Stored payload

---

## 📡 Events

### `MessageSubmitted`

Emitted when a new message is successfully stored.

**Fields:**

* `source_chain`
* `tx_hash`
* `payload`

---

## 🚀 Use Cases

* Cross-chain state verification
* Oracle data bridging
* Cross-chain governance messaging
* Event relaying between blockchains
* Foundation for token bridges

---

## 🔮 Future Improvements

This is a **minimal prototype**. To make it production-ready:

* ✅ Add validator signatures / multisig verification
* ✅ Implement Merkle proof verification
* ✅ Integrate relayer network
* ✅ Add access control (admin / validator roles)
* ✅ Introduce fee mechanism
* ✅ Support binary payloads (`Bytes` instead of `Symbol`)
* ✅ Prevent cross-chain replay attacks (chain-specific nonce)

---

## 🛠 Tech Stack

* **Soroban SDK (Rust)**
* Stellar Smart Contracts
* WASM (wasm32 target)

---

## 🧪 How to Build

```bash
stellar contract build
```

---

## 📖 Example Usage

### Submit Message

```bash
submit_message("ETH", tx_hash, "TRANSFER_CONFIRMED")
```

---

### Verify Message

```bash
verify_message(tx_hash)
```

---

### Get Message

```bash
get_message(tx_hash)
```

---

## 🔗 Deployed Smart Contract Link

XXX

---

## ⚠️ Disclaimer

This project is a **proof-of-concept** and is **NOT production-ready**.

Cross-chain systems are complex and require:

* Strong cryptographic guarantees
* Secure validator design
* Protection against fraud and replay attacks

Use this as a **learning foundation or hackathon prototype only**.

---

## 🤝 Contributing

Contributions, ideas, and improvements are welcome!

Feel free to fork the repo and submit a PR 🚀

---

## 📜 License

MIT License
