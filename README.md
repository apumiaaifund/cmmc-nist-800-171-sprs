# cmmc-nist-800-171-sprs

[![M8ven Score](https://m8ven.io/badge/apumiaaifund/cmmc-nist-800-171-sprs)](https://m8ven.io/server/apumiaaifund/cmmc-nist-800-171-sprs)

**Zero-Float Rust 2021 (`#![forbid(unsafe_code)]`, 0 external dependencies) verification engine for US DoD CMMC 2.0 & NIST SP 800-171 Supplier Performance Risk System (SPRS) scoring.**

## Core Invariants
- **Exact DoD SPRS Arithmetic (`-203` .. `+110`):** Deterministic `i64` penalty subtraction across 1-point, 3-point, and 5-point NIST SP 800-171 controls with zero floating-point drift.
- **POA&M Eligibility Gate:** Enforces the `>= 88` threshold and zero unmet 5-point critical controls required for CMMC Level 2 conditional certification.

## Live Ecosystem & Verification
- **Cryptographic Provenance & MCP Gateway:** `https://apumia.space`
- **Enterprise Trust & Procurement Center:** `https://apumiaaifund.github.io/trust/`
