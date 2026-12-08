#!/bin/bash
cd /tmp/mp || exit 1
rm -f _p2.py
export PATH="$HOME/.cargo/bin:$PATH"
cargo check -p donor_core 2>&1 | tail -3
