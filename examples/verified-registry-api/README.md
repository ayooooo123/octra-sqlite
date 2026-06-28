# Verified Registry Read API

Tiny read-only HTTP example over a canonical, owner-curated allowlist.

This shows the registry pattern: a small, public, mostly-read dataset whose
value is that **anyone can re-run the query and verify the answer came from
chain** (`octra-sqlite verify registry` / `.proof`). The owner curates the
list; everyone else reads and audits it. No trusted server in the loop.

This is an application integration example, not a supported server framework.
It reuses the same Rust client boundary as the CLI. Writes (curating the
allowlist) go through the CLI as the owner; this process only reads.

## Create the database

Create a Circle-backed database and seed it with the example allowlist:

```sh
octra-sqlite new registry < examples/verified-registry.sql
octra-sqlite registry ".tables"
octra-sqlite verify registry
```

## Run the API

```sh
cargo run --example verified-registry-api
```

Look up a single address — the canonical "is this verified?" answer:

```sh
curl http://127.0.0.1:8788/contracts/0x0000000000000000000000000000000000000a11
```

```json
{
  "database": "registry",
  "address": "0x0000000000000000000000000000000000000a11",
  "verified": true,
  "row": { "address": "0x...a11", "chain": "Ethereum", "status": "active", ... }
}
```

A revoked entry returns `"verified": false`; an unknown address returns
`"verified": false` with `"row": null`.

List with optional filters:

```sh
curl 'http://127.0.0.1:8788/contracts?chain=Ethereum&status=active'
curl 'http://127.0.0.1:8788/contracts?category=bridge'
```

Use a different saved database or address:

```sh
OCTRA_SQLITE_DATABASE=registry \
OCTRA_SQLITE_API_ADDR=127.0.0.1:9001 \
cargo run --example verified-registry-api
```

## Routes

```text
GET /health
GET /contracts/<address>
GET /contracts?chain=&category=&status=
```

## Curate the allowlist (owner only)

Adding, revoking, or removing entries is an owner write through the CLI:

```sh
octra-sqlite registry "insert into contract(address,chain,label,category,status,verified_month,source_url) values ('0x...','Ethereum','New Token','token','active','2026-06-01','https://example.org/new');"
octra-sqlite registry "update contract set status = 'revoked' where address = '0x...';"
```

Prefer marking entries `revoked` over deleting them, so the allowlist keeps a
queryable history of what was once trusted.
