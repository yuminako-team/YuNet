//! yk-consensus: pont ABCI/CometBFT (squelette)

pub trait AbciApp {
    fn info(&self) -> String { "yk-consensus".into() }
    fn init_chain(&mut self) {}
    fn check_tx(&self, _tx: &[u8]) -> bool { true }
    fn deliver_tx(&mut self, _tx: &[u8]) {}
    fn commit(&mut self) -> Vec<u8> { vec![] }
}

pub struct AbciBridge;

impl AbciBridge {
    pub fn start(&self) {
        // Placeholder for ABCI server/client bridge
    }
}
