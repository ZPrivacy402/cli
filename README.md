# ZPrivacy402 CLI

[![Crates.io](https://img.shields.io/crates/v/zprivacy402)](https://crates.io/crates/zprivacy402)
[![CI](https://github.com/ZPrivacy402/cli/workflows/CI/badge.svg)](https://github.com/ZPrivacy402/cli/actions)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)

**Command-line interface for ZPrivacy402 Risk Engine with zk-STARK proofs**

Secure your autonomous AI agent payments on Solana with production-grade risk assessment, post-quantum cryptographic proofs, and on-chain verification.

## Features

- ⚡ **Real-time Risk Assessment** - TRUSTLINE framework with 4 security guards
- 🔒 **zk-STARK Proofs** - Post-quantum secure, no trusted setup required
- 🌐 **Solana Integration** - Native blockchain submission via Bonsol
- 📊 **Beautiful Terminal UI** - Rich formatting with progress indicators
- ⚙️ **Multi-Profile Config** - Manage mainnet, devnet, testnet configs
- 🚀 **Fast & Lightweight** - Native Rust performance, <10MB binary

## Quick Start

### Installation

#### Cargo (Recommended)

```bash
cargo install zprivacy402
```

#### Binary Releases

Download pre-built binaries from [Releases](https://github.com/ZPrivacy402/cli/releases):

```bash
# Linux
curl -L https://github.com/ZPrivacy402/cli/releases/latest/download/zprivacy402-linux-amd64 -o zprivacy402
chmod +x zprivacy402
sudo mv zprivacy402 /usr/local/bin/

# macOS
brew install zprivacy402/tap/zprivacy402

# Windows
winget install zprivacy402
```

#### Build from Source

```bash
git clone https://github.com/ZPrivacy402/cli
cd cli
cargo build --release
```

### Initialize Configuration

```bash
zprivacy402 init
```

This will guide you through interactive setup:
- Select Solana network (devnet, mainnet-beta, testnet)
- Configure risk approval threshold
- Set zk-STARK security level

## Usage

### Assess Transaction Risk

```bash
zprivacy402 assess \
  --amount 250 \
  --recipient 7xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU \
  --intent "Purchase laptop under $1500" \
  --save assessment.json
```

**Output:**
```
┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓
┃   ZPrivacy402 Risk Assessment          ┃
┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛

→  Analyzing transaction...
   Amount: 250 USDC
   Recipient: 7xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU
   Intent: "Purchase laptop under $1500"

Status: APPROVED ✓
Overall Risk Score: 87/100

╔════════════╦═══════╦════════╦═══════════════════════════╗
║ Guard      ║ Score ║ Status ║ Details                   ║
╠════════════╬═══════╬════════╬═══════════════════════════╣
║ intent     ║ 100/100 ║   ✓    ║ No prompt injection       ║
║ route      ║ 100/100 ║   ✓    ║ Merchant verified         ║
║ subscription║ 100/100 ║   ✓    ║ No subscription detected  ║
║ toolchain  ║ 100/100 ║   ✓    ║ No tampering detected     ║
╚════════════╩═══════╩════════╩═══════════════════════════╝

✓  Assessment saved to: assessment.json
```

### Generate zk-STARK Proof

```bash
zprivacy402 prove \
  --assessment assessment.json \
  --security 128 \
  --output proof.json
```

**Output:**
```
┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓
┃   zk-STARK Proof Generation            ┃
┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛

→  Loading assessment...
   Risk Score: 87/100
   Status: APPROVED

→  Configuring zk-STARK prover...
   Security Level: 128 bits
   FRI Queries: 27
   Blowup Factor: 8x
   Grinding Factor: 20

 [████████████████████████████████████████] 100% Proof generation complete!

Proof Generated Successfully! ✓

Proof Metadata:
  Generation Time: 2.34s
  Proof Size: 512 bytes
  Security Level: 128 bits
  Soundness Error: 2^-128

✓  Proof saved to: proof.json
```

### Verify Proof

```bash
# Local verification
zprivacy402 verify --proof proof.json

# On-chain verification via Bonsol
zprivacy402 verify --proof proof.json --on-chain
```

### Submit to Solana

```bash
zprivacy402 submit \
  --proof proof.json \
  --wallet ~/.config/solana/id.json \
  --rpc-url https://api.devnet.solana.com
```

**Output:**
```
┏━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┓
┃   Submit to Solana Blockchain          ┃
┗━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━┛

→  Connecting to Solana...
→  Submitting proof to Bonsol...

✓ Transaction submitted successfully!

🔗 Signature: 5j7Xqr...3kL9p
🌐 Explorer: https://explorer.solana.com/tx/5j7Xqr...3kL9p?cluster=devnet

⏳ Waiting for confirmation...
✓ Transaction confirmed on-chain!
```

## Commands

### Risk Assessment

```bash
zprivacy402 assess [OPTIONS]
  -a, --amount <AMOUNT>          Transaction amount in USDC
  -r, --recipient <ADDRESS>      Recipient wallet address
  -i, --intent <TEXT>            Transaction intent/description
  -m, --metadata <FILE>          Transaction metadata JSON file
  --threshold <0-100>            Approval threshold (default: 70)
  --intent-guard <BOOL>          Enable Intent Guard (default: true)
  --route-guard <BOOL>           Enable Route Guard (default: true)
  --subscription-guard <BOOL>    Enable Subscription Guard (default: true)
  --toolchain-guard <BOOL>       Enable Toolchain Guard (default: true)
  -s, --save <FILE>              Save assessment result
```

### Proof Generation

```bash
zprivacy402 prove [OPTIONS]
  -a, --assessment <FILE>        Risk assessment JSON file
  -s, --security <BITS>          Security level: 96, 128, 192, 256 (default: 128)
  --queries <N>                  Number of FRI queries (default: 27)
  --blowup <N>                   Blowup factor (default: 8)
  --grinding <N>                 Grinding factor (default: 20)
  -o, --output <FILE>            Output proof file
  --save-metadata                Save proof metadata separately
```

### Proof Verification

```bash
zprivacy402 verify [OPTIONS]
  -p, --proof <FILE>             Proof JSON file
  --on-chain                     Verify on Solana via Bonsol
  --rpc-url <URL>                Solana RPC URL
```

### Transaction Submission

```bash
zprivacy402 submit [OPTIONS]
  -p, --proof <FILE>             Proof JSON file
  -w, --wallet <FILE>            Wallet keypair file
  --rpc-url <URL>                Solana RPC URL
  --program-id <ID>              Bonsol program ID
  -y, --yes                      Skip confirmation prompt
```

### Configuration

```bash
zprivacy402 config show                    # Show current config
zprivacy402 config set <key> <value>       # Set config value
zprivacy402 config get <key>               # Get config value
zprivacy402 config list                    # List all profiles
zprivacy402 config new <profile>           # Create new profile
zprivacy402 config use <profile>           # Switch profile
```

### Wallet Operations

```bash
zprivacy402 wallet balance --wallet <FILE>     # Check balance
zprivacy402 wallet new --output <FILE>         # Generate new wallet
zprivacy402 wallet pubkey --wallet <FILE>      # Show public key
```

### Status Check

```bash
zprivacy402 status --signature <SIG>       # Check transaction status
zprivacy402 status --signature <SIG> --watch 5  # Poll every 5 seconds
```

## Configuration

Configuration file location: `~/.config/zprivacy402/config.toml`

### Default Configuration

```toml
profile = "default"

[risk_engine]
approval_threshold = 70
intent_guard_enabled = true
route_guard_enabled = true
subscription_guard_enabled = true
toolchain_guard_enabled = true

[zk_stark]
security_level = 128
num_queries = 27
blowup_factor = 8
grinding_factor = 20

[solana]
rpc_url = "https://api.devnet.solana.com"
bonsol_program_id = "BoNsHRcyLLNdtnoDf8hiCNZpyehMC4FDMxs6NTxFi3ew"
commitment = "confirmed"
```

### Environment Variables

```bash
export ZPRIVACY402_CONFIG=/path/to/config.toml
export SOLANA_RPC_URL=https://api.mainnet-beta.solana.com
export SOLANA_WALLET=~/.config/solana/id.json
export BONSOL_PROGRAM_ID=BoNsHRcyLLNdtnoDf8hiCNZpyehMC4FDMxs6NTxFi3ew
```

## Examples

### Complete Transaction Flow

```bash
# 1. Initialize CLI
zprivacy402 init

# 2. Assess transaction
zprivacy402 assess \
  --amount 500 \
  --recipient 7xKXtg2CW87d97TXJSDpbD5jBkheTqA83TZRuJosgAsU \
  --intent "Purchase gaming laptop" \
  --save assessment.json

# 3. Generate proof
zprivacy402 prove \
  --assessment assessment.json \
  --security 128 \
  --output proof.json

# 4. Verify proof locally
zprivacy402 verify --proof proof.json

# 5. Submit to Solana
zprivacy402 submit \
  --proof proof.json \
  --wallet ~/.config/solana/id.json

# 6. Check status
zprivacy402 status --signature <returned_signature>
```

### Using with Metadata

```bash
# Create metadata.json
cat > metadata.json <<EOF
{
  "merchant": "LaptopStore Inc",
  "category": "electronics",
  "subscription": false,
  "tools_used": ["price_compare", "inventory_check"]
}
EOF

# Assess with metadata
zprivacy402 assess \
  --amount 1200 \
  --recipient verified_merchant_123 \
  --intent "Buy laptop with warranty" \
  --metadata metadata.json \
  --save assessment.json
```

### Custom Guard Configuration

```bash
# Disable subscription guard for this transaction
zprivacy402 assess \
  --amount 50 \
  --recipient store_456 \
  --intent "Subscribe to premium plan" \
  --subscription-guard false \
  --threshold 60
```

## Architecture

```
┌─────────────────────────────────────────────┐
│            ZPrivacy402 CLI                  │
├─────────────────────────────────────────────┤
│  Commands:                                  │
│  • assess  → Risk Engine → Guards           │
│  • prove   → zk-STARK Prover → Winterfell   │
│  • verify  → Verifier → Local/Bonsol        │
│  • submit  → Solana Client → RPC            │
└─────────────────────────────────────────────┘
              ↓                    ↓
    ┌──────────────────┐  ┌────────────────┐
    │  TRUSTLINE       │  │  zk-STARK      │
    │  Guards:         │  │  Prover:       │
    │  • Intent        │  │  • Winterfell  │
    │  • Route         │  │  • AIR         │
    │  • Subscription  │  │  • FRI         │
    │  • Toolchain     │  │  • Bonsol      │
    └──────────────────┘  └────────────────┘
              ↓                    ↓
    ┌──────────────────────────────────────┐
    │      Solana Blockchain (Bonsol)      │
    │  • On-chain Verification             │
    │  • Proof Storage                     │
    │  • Transaction Finality              │
    └──────────────────────────────────────┘
```

## Performance

| Operation | Time | Notes |
|-----------|------|-------|
| Risk Assessment | <100ms | All 4 guards enabled |
| Proof Generation (128-bit) | 1-3s | Depends on trace complexity |
| Proof Verification | <50ms | Local verification |
| On-chain Submission | 2-5s | Network dependent |
| On-chain Verification | ~400ms | Bonsol program execution |

## Security

### zk-STARK Properties

- **Post-Quantum Secure**: Resistant to quantum computer attacks
- **No Trusted Setup**: No ceremony or toxic waste
- **Soundness**: Error probability ≤ 2^-128 (128-bit security)
- **Privacy**: Zero-knowledge proofs reveal nothing beyond validity

### Best Practices

1. **Keep Wallet Safe**: Never share your keypair file
2. **Verify Proofs**: Always verify before submission
3. **Use Mainnet Carefully**: Test on devnet first
4. **Monitor Transactions**: Check explorer links
5. **Update Regularly**: Keep CLI version current

## Troubleshooting

### Common Issues

**Problem**: `Error: Connection refused`
```bash
# Solution: Check RPC URL
zprivacy402 config set solana.rpc_url https://api.devnet.solana.com
```

**Problem**: `Error: Insufficient balance`
```bash
# Solution: Check wallet balance
zprivacy402 wallet balance --wallet ~/.config/solana/id.json
```

**Problem**: `Error: Proof verification failed`
```bash
# Solution: Regenerate proof with correct parameters
zprivacy402 prove --assessment assessment.json --security 128 --output proof.json
```

## Contributing

We welcome contributions! See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

## License

MIT License - see [LICENSE](LICENSE) file for details.

## Links

- **Website**: https://zprivacy402.com
- **Documentation**: https://zprivacy402.com/docs
- **SDK Repository**: https://github.com/ZPrivacy402/risk-engine-sdk
- **Twitter/X**: [@ZPrivacy402](https://x.com/ZPrivacy402)

---

**Built with ❤️ by the ZPrivacy402 team**

For support, email dev@zprivacy402.com
