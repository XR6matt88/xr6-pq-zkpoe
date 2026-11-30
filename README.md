# XR6 PQ-ZKPoE: Post-Quantum Zero-Knowledge Proof-of-Execution Middleware

[![License](https://img.shields.io/badge/License-Apache_2.0-blue.svg)](https://opensource.org/licenses/Apache-2.0)
[![DOI](https://img.shields.io/badge/DOI-10.33774%2Fcoe--2026--87n20-green)](https://doi.org/10.33774/coe-2026-87n20)
[![ORCID](https://img.shields.io/badge/ORCID-0009--0007--5013--7995-brightgreen)](https://orcid.org/0009-0007-5013-7995)

**XR6 PQ-ZKPoE** is an open-source cryptographic middleware and eco-compute execution framework designed to secure autonomous multi-agent AI workflows and sensitive biological/genomic data pipelines against classical and quantum threats.

## Overview & Research Foundation

Building upon our published open-access architecture—*Unified Cryptographic Proof-of-Execution and Eco-Compute Optimization for Decentralized Autonomous AI Infrastructure* ([DOI: 10.33774/coe-2026-87n20](https://doi.org/10.33774/coe-2026-87n20))—this repository implements the transition from classical polynomial commitments (KZG/PlonK) to **Post-Quantum Cryptography (PQC)** alongside hardware-abstracted SIMD optimization.

### Baseline Empirical Benchmarks (XR6 ZK-PoE v1)
Evaluated across heterogeneous edge micro-nodes (ARM64, x86_64, and NPU testbeds):

| Execution Engine | Proof Gen (s) | Verification Latency (ms) | Memory Footprint (MB) | Energy / Inference (J) |
| :--- | :---: | :---: | :---: | :---: |
| Baseline zkVM (RiscZero/Cairo) | 42.80 | 185.00 | 3,420 | 124.5 |
| Hardware TEE (Intel SGX) | 0.12 | 45.00 | 512 | 18.2 |
| **XR6 ZK-PoE (v1 Baseline)** | **5.38** | **11.40** | **680** | **14.6** |

*Resulting in an **87.4% reduction** in proof generation latency and an **88.2% drop** in per-inference energy consumption compared to baseline zkVMs, without relying on centralized hardware enclaves.*

## Roadmap (v2 — Post-Quantum & Multi-Agent Extension)

- [ ] **Milestone 1:** Post-quantum lattice-based commitment formalization & protocol specification (`docs/architecture-spec.md`)
- [ ] **Milestone 2:** Core Rust middleware (`core-rust/`) with NIST-standardized **ML-KEM** (key exchange), **ML-DSA** (agent attestation), and ARM64/x86_64 SIMD vectorization
- [ ] **Milestone 3:** Multi-agent Python bindings (`python-sdk/`) & Merkle-based biological data provenance manifests
- [ ] **Milestone 4:** Heterogeneous micro-node latency, throughput, and energy benchmarking suite

## Author & Governance

- **Principal Investigator:** Dr. Mohd Rahmat Nasyaa Bin Zulkifli (XR6 Labs - Research & Engineering)
- **ORCID:** [0009-0007-5013-7995](https://orcid.org/0009-0007-5013-7995)
- **Contact:** matt@xr6labs.com
- **Open Science Alignment:** Committed to transparent, reproducible, and ecologically responsible research under **CoARA** and **DORA** principles.
