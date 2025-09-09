# yunet

Modular, decentralized P2P node (Rust workspace).

Modules:
- yk-p2p: Networking (Kademlia DHT, GossipSub PubSub, Noise over TCP/QUIC) — scaffolded.
- yk-store: Local key/value and content-addressed storage (BLAKE3). RocksDB optional via `--features yk-store/rocksdb`.
- yk-crypto: Keys and identities (Ed25519 via ed25519-dalek).
- yk-runtime: WASM runtime (Wasmtime) to run sandboxed apps.
- yk-consensus: ABCI bridge for CometBFT — scaffolded.
- yk-rpc: RPC facade (JSON-RPC/gRPC) — scaffolded.

Status: initial scaffolding compiles. Networking/ABCI/RPC are placeholders to flesh out.

Build:
- `cargo build` — builds the workspace on stable Rust 1.76+.

Run:
- `cargo run` — starts the demo binary; generates a key, stores a blob, and starts the stub P2P.

Tests:
- `cargo test --workspace` — runs unit tests across crates.

Features:
- `yk-p2p/libp2p` — enable libp2p implementation hooks (not yet wired).
- `yk-store/rocksdb` — enable RocksDB backend (requires native libs).
