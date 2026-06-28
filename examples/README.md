# Examples

Runnable examples for `octra-sqlite` live here so the top-level README can stay
minimal.

## Remilia Collections

The default config includes the public `remilia` example database. This
walkthrough creates your own `my_collections` database so the example is safe to
edit.

Create a new Circle-backed database and seed it with the example SQL:

```sh
octra-sqlite new my_collections < examples/remilia-collections.sql
```

Read it back:

```sh
octra-sqlite my_collections "select name, launched_month, relationship, chain from collection order by launched_month, name;"
```

Add a collection:

```sh
octra-sqlite my_collections "insert into collection(name,opensea_slug,chain,relationship,launched_month,date_precision) values ('Example Collection','example-collection','Ethereum','Remilia adjacent','2026-06-01','month');"
```

Update a collection:

```sh
octra-sqlite my_collections "update collection set relationship = 'Remilia' where name = 'Example Collection';"
```

Delete a collection:

```sh
octra-sqlite my_collections "delete from collection where name = 'Example Collection';"
```

Inspect the live Circle-backed database:

```sh
octra-sqlite my_collections ".tables"
octra-sqlite my_collections ".schema collection"
octra-sqlite status my_collections
octra-sqlite verify my_collections
```

## Remilia Read API

[`remilia-read-api/`](./remilia-read-api/) is a tiny read-only Rust HTTP
example. It shows how an application can build on the same client boundary as
the CLI without making this repo a web framework.

```sh
cargo run --example remilia-read-api
curl http://127.0.0.1:8787/collections/milady
```

## Verified Registry

A canonical, owner-curated allowlist of verified contract addresses. This is
the registry pattern: a small, public, mostly-read dataset whose value is that
anyone can re-run a query and verify the answer against chain.

Create a Circle-backed database and seed it with the example allowlist:

```sh
octra-sqlite new registry < examples/verified-registry.sql
```

Ask whether an address is on the active allowlist:

```sh
octra-sqlite registry "select status from contract where lower(address) = lower('0x0000000000000000000000000000000000000a11');"
```

List the active entries for one chain:

```sh
octra-sqlite registry "select address, label, category from contract where chain = 'Ethereum' and status = 'active' order by label;"
```

Verify the live database against chain:

```sh
octra-sqlite verify registry
```

[`verified-registry-api/`](./verified-registry-api/) wraps the same data in a
tiny read-only HTTP API:

```sh
cargo run --example verified-registry-api
curl http://127.0.0.1:8788/contracts/0x0000000000000000000000000000000000000a11
```
