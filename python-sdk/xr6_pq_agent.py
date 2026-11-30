"""
XR6 PQ-ZKPoE Python SDK Adapter
Lightweight wrapper for verifiable multi-agent biological data inference.
"""

import hashlib
from dataclasses import dataclass


@dataclass
class BioDataProvenanceRecord:
    agent_id: str
    dataset_digest: str
    inference_digest: str
    pqc_scheme: str = "ML-DSA-65 / ML-KEM-768"

    def verify_integrity(self, raw_dataset: bytes, raw_output: bytes) -> bool:
        expected_in = hashlib.sha256(raw_dataset).hexdigest()
        expected_out = hashlib.sha256(raw_output).hexdigest()
        return (
            self.dataset_digest == expected_in
            and self.inference_digest == expected_out
        )
