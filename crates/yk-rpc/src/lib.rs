//! yk-rpc: API RPC (squelette)

pub trait NodeRpc {
	fn ping(&self) -> String { "pong".into() }
	fn put(&self, _key: Vec<u8>, _val: Vec<u8>) {}
	fn get(&self, _key: Vec<u8>) -> Option<Vec<u8>> { None }
	fn publish(&self, _topic: String, _data: Vec<u8>) {}
}

pub struct RpcServer;

impl RpcServer {
	pub fn start(&self, _addr: &str) {
		// Placeholder for JSON-RPC or gRPC server
	}
}
