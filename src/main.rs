use yk_crypto::Keypair;
use yk_p2p::{P2pConfig, P2pHandle};
use yk_store::Store;
use yk_runtime::Runtime;

fn main() {
    // crypto
    let keys = Keypair::generate();
    let pk = keys.public_key_bytes();

    // storage
    let store = Store::open_in_memory();
    store.put(b"hello", b"world");
    let cid = store.put_blob(b"lorem ipsum");
    let fetched = store.get_blob(&cid).unwrap();

    // runtime
    let _rt = Runtime::new();

    // p2p
    let p2p = P2pHandle::new(P2pConfig::default());
    p2p.start();

    println!("yunet bootstrapped, pk=0x{:02x?}, blob={} bytes", pk, fetched.len());
}
