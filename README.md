# crypto-x402

Example repository for [pay.sh](https://pay.sh) — a pay-per-request crypto price API using the [x402](https://x402.org) payment protocol on Solana.

A `pay` gateway sits in front of a plain Rust API, handling 402 challenges, USDC payment verification, and settlement.

```
pay CLI ──→ pay gateway (1402) ──→ Rust upstream API (3000)
              handles 402,            plain JSON API
              verify, settle
```

## Run

**Terminal 1** — start the upstream API:

```bash
cargo run
```

**Terminal 2** — start the pay gateway with debugger:

```bash
pay --sandbox server start provider.yml --debugger
```

**Terminal 3** — test:

```bash
pay --sandbox curl "http://127.0.0.1:1402/price?token=SOL"
```

Open **http://127.0.0.1:1402/** for the payment debugger UI.

## Response

```json
{
  "token": "SOL",
  "data": { "price": 148.75, "change24h": 2.34 },
  "timestamp": "2025-01-01T00:00:00+00:00"
}
```

## Pricing

Configured in `provider.yml` — currently **$0.01 USDC** per request on `localnet`. Change `price_usd` or `operator.network` as needed.

## Files

| File | Purpose |
|---|---|
| `src/main.rs` | Plain upstream API (no payment logic) |
| `provider.yml` | Pay gateway config: endpoints, pricing, network |
| `Cargo.toml` | Rust dependencies |
