//! yk-consensus: pont ABCI/CometBFT (squelette)

pub trait AbciApp {
    fn info(&self) -> String { "yk-consensus".into() }
}

pub struct AbciBridge;

impl AbciBridge {
    pub fn start(&self) {
        // Placeholder for ABCI server/client bridge
    }
}
