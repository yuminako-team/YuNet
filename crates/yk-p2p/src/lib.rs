//! yk-p2p: réseau P2P modulaire (squelette)

#[derive(Clone, Debug)]
pub enum Transport { Tcp, Quic }

#[derive(Clone, Debug)]
pub enum Security { Noise }

#[derive(Clone, Debug)]
pub struct P2pConfig {
    pub listen_addr: String,
    pub transport: Transport,
    pub security: Security,
    pub enable_kademlia: bool,
    pub enable_gossipsub: bool,
}

impl Default for P2pConfig {
    fn default() -> Self {
        Self {
            listen_addr: "/ip4/0.0.0.0/tcp/0".to_string(),
            transport: Transport::Tcp,
            security: Security::Noise,
            enable_kademlia: true,
            enable_gossipsub: true,
        }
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
