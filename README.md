![Laravel Rust LGPD Records](banners/laravel-rust-lgpd-records.png)

# Laravel Rust LGPD Records

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-lgpd-records?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-lgpd-records/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-lgpd-records/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-lgpd-records/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-lgpd-records?style=flat-square)](LICENSE.md)

LGPD records of processing activities (art. 37) for [Laravel for Rust](https://laravel.com/rust): the controller, the data protection officer (art. 41) and each processing activity, joined with the personal data declared on the [laravel-rust-lgpd](https://github.com/jeffersongoncalves/laravel-rust-lgpd) models it processes. `lgpd:ropa` prints or exports the record, and `privacy_policy` renders a privacy policy page from it, in English or Portuguese.

Rust port of [jeffersongoncalves/laravel-lgpd-records](https://github.com/jeffersongoncalves/laravel-lgpd-records).

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.
>
> This crate gives you tooling. It does not make you compliant on its own; the policy text needs legal review.

## Installation

```toml
[dependencies]
laravel-rust-lgpd = { git = "https://github.com/jeffersongoncalves/laravel-rust-lgpd" }
laravel-rust-lgpd-records = { git = "https://github.com/jeffersongoncalves/laravel-rust-lgpd-records" }
```

```rust
providers.add(LgpdServiceProvider::new().model(
    ModelSpec::new("Customer", "customers")
        .field(Field::new("email"))
        .field(Field::new("health_notes").category(DataCategory::Sensitive)),
));
providers.add(laravel_rust_lgpd_records::LgpdRecordsServiceProvider); // migration + lgpd:ropa
```

| Env | |
|---|---|
| `LGPD_CONTROLLER_NAME` | Controller name, default `APP_NAME` |
| `LGPD_CONTROLLER_DOCUMENT` | CNPJ/CPF |
| `LGPD_CONTROLLER_CONTACT` | Contact |
| `LGPD_DPO_NAME`, `LGPD_DPO_EMAIL`, `LGPD_DPO_PHONE` | Data protection officer |

## Usage

```rust
use laravel_rust_lgpd::LegalBasis;
use laravel_rust_lgpd_records::{Activity, Locale, Recipient, Transfer, export, privacy_policy, register};

register(Activity {
    name: "Customer support".into(),
    purpose: "Answer tickets".into(),
    legal_basis: Some(LegalBasis::Contract),
    data_subjects: vec!["Customers".into()],
    models: vec!["Customer".into()], // its declared columns join the record
    recipients: vec![Recipient { name: "Zendesk".into(), role: Some("processor".into()) }],
    international_transfers: vec![Transfer { country: "United States".into(), mechanism: Some("standard_clauses".into()) }],
    retention: Some("5 years".into()),
    ..Activity::default()
}).await?;

export().await?;                                              // {"controller", "dpo", "activities": [..]}
let html = privacy_policy(Locale::PtBr, Some("/privacidade/solicitacoes")).await?; // <article class="lgpd-privacy-policy">
```

Roles: `processor`, `controller`, `public_authority`. Transfer mechanisms (art. 33): `adequacy`, `standard_clauses`, `specific_clauses`, `binding_corporate_rules`, `seals_certificates`, `specific_consent`. Unknown values are shown as given. The page escapes every value; style it through its classes (`lgpd-privacy-policy`, `lgpd-dpo`).

```bash
your-app lgpd:ropa          # one line per activity
your-app lgpd:ropa --json   # the full record
```

## Errors

Every function returns `laravel::Result` (a failed query is an error). Differences from the PHP package: the policy is a function returning HTML instead of a Blade component, with English and Portuguese built in.

## Testing

```bash
cargo test
```

On Windows, run the database tests in Docker (`rust:1`); SQLite paths on `D:\` trip the test database.

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
