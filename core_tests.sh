#!/bin/bash
cd /tmp/mp || exit 1
export PATH="/tmp/dl/flutter/bin:$HOME/.cargo/bin:$PATH"
cargo test -p donor_core 2>&1 | grep -E "test result|running [0-9]+ tests"
