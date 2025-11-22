#!/bin/bash

# ZPrivacy402 CLI - Basic Usage Examples

# 1. Initialize configuration
echo "Initializing ZPrivacy402 CLI..."
zprivacy402 init --yes

# 2. Assess a simple transaction
echo -e "\n=== Assessing Transaction ==="
zprivacy402 assess \
  --amount 100 \
  --recipient "7xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU" \
  --intent "Purchase software license" \
  --save assessment.json

# 3. Generate zk-STARK proof
echo -e "\n=== Generating Proof ==="
zprivacy402 prove \
  --assessment assessment.json \
  --security 128 \
  --output proof.json

# 4. Verify proof locally
echo -e "\n=== Verifying Proof ==="
zprivacy402 verify --proof proof.json

# 5. Show configuration
echo -e "\n=== Configuration ==="
zprivacy402 config show

echo -e "\n✓ Basic usage demonstration complete!"
