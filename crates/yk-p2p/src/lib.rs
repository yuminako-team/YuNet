//! yk-p2p: réseau P2P modulaire (squelette)

pub struct P2pConfig {
    pub listen_addr: String,
}

impl Default for P2pConfig {
    fn default() -> Self {
        Self { listen_addr: "/ip4/0.0.0.0/tcp/0".to_string() }
    }
}

pub struct P2pHandle;

impl P2pHandle {
    pub fn new(_cfg: P2pConfig) -> Self { Self }
    pub fn start(&self) {
        // For now, just simulate starting a network service.
        #[cfg(feature = "libp2p")]
        {
            // Placeholder for libp2p initialization.
            tracing::info!("yk-p2p start (libp2p feature on)");
        }
    }

    // --- DHT API (placeholder) ---
    pub fn bootstrap(&self, _peers: &[String]) {}
    pub fn put_record(&self, _key: &[u8], _value: &[u8]) {}
    pub fn get_record(&self, _key: &[u8]) -> Option<Vec<u8>> { None }

    // --- PubSub API (placeholder) ---
    pub fn subscribe(&self, _topic: &str) {}
    pub fn publish(&self, _topic: &str, _data: &[u8]) {}

    // --- Connections ---
    pub fn dial(&self, _addr: &str) {}
}
