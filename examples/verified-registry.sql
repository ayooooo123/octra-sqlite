create table contract(
  address text primary key,
  chain text not null,
  label text not null,
  category text not null,
  status text not null,
  verified_month text not null,
  source_url text not null
);

insert into contract(
  address,
  chain,
  label,
  category,
  status,
  verified_month,
  source_url
)
values
  ('0x0000000000000000000000000000000000000a11','Ethereum','Example Token','token','active','2026-01-01','https://example.org/a11'),
  ('0x0000000000000000000000000000000000000b22','Ethereum','Example Marketplace','marketplace','active','2026-01-01','https://example.org/b22'),
  ('0x0000000000000000000000000000000000000c33','Ethereum','Example Bridge','bridge','active','2026-02-01','https://example.org/c33'),
  ('0x0000000000000000000000000000000000000d44','Base','Example Token (Base)','token','active','2026-02-01','https://example.org/d44'),
  ('0x0000000000000000000000000000000000000e55','Ethereum','Deprecated Token','token','revoked','2026-03-01','https://example.org/e55');
