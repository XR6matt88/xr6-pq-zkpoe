//! XR6 PQ-ZKPoE Core Cryptographic & Eco-Compute Primitives
//! Implements three-tier reduction and post-quantum agent provenance stubs.

use sha2::{Digest, Sha256};

#[derive(Debug, Clone)]
pub struct AgentProvenanceManifest {
    pub agent_id: String,
    pub model_commitment: [u8; 32],
    pub input_hash: [u8; 32],
    pub output_hash: [u8; 32],
}

impl AgentProvenanceManifest {
    pub fn new(agent_id: &str, weights: &[u8], input: &[u8], output: &[u8]) -> Self {
        Self {
            agent_id: agent_id.to_string(),
            model_commitment: Self::hash_bytes(weights),
            input_hash: Self::hash_bytes(input),
            output_hash: Self::hash_bytes(output),
        }
    }

    pub fn compute_lineage_digest(&self) -> [u8; 32] {
        let mut hasher = Sha256::new();
        hasher.update(self.agent_id.as_bytes());
        hasher.update(self.model_commitment);
        hasher.update(self.input_hash);
        hasher.update(self.output_hash);
        hasher.finalize().into()
    }

    fn hash_bytes(data: &[u8]) -> [u8; 32] {
        let mut hasher = Sha256::new();
        hasher.update(data);
        hasher.finalize().into()
    }
}
