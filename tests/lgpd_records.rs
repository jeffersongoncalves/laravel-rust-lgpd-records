use laravel::config::Env;
use laravel::testing::prelude::*;
use laravel_rust_lgpd::{
    DataCategory, Field, LegalBasis, LgpdField, LgpdServiceProvider, ModelSpec,
};
use laravel_rust_lgpd_records::{
    Activity, LgpdRecordsServiceProvider, Locale, Recipient, Transfer, export, privacy_policy,
    register,
};

fn app() -> Application {
    Application::configure()
        .replace_env(Env::from_iter([
            ("APP_ENV", "testing"),
            (
                "APP_KEY",
                "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
            ),
            ("APP_NAME", "Acme"),
            ("LGPD_CONTROLLER_DOCUMENT", "00.000.000/0001-00"),
            ("LGPD_DPO_NAME", "Bia"),
            ("LGPD_DPO_EMAIL", "dpo@acme.test"),
            ("DB_CONNECTION", "primary"),
            ("DATABASE_URL", "sqlite::memory:"),
        ]))
        .with_providers(|providers| {
            providers.add(
                LgpdServiceProvider::new().model(
                    ModelSpec::new("Customer", "customers")
                        .field(Field::new("email"))
                        .field(Field::new("health_notes").category(DataCategory::Sensitive)),
                ),
            );
            providers.add(LgpdRecordsServiceProvider);
        })
        .refresh_database()
        .create()
}

#[tokio::test]
async fn exports_the_records_and_renders_the_policy() {
    app()
        .scope(async || {
            let empty = privacy_policy(Locale::En, None).await?;
            assert!(empty.contains("No processing activities registered yet."));

            register(Activity {
                name: "Customer support".into(),
                purpose: "Answer <tickets>".into(),
                legal_basis: Some(LegalBasis::Contract),
                data_subjects: vec!["Customers".into()],
                models: vec!["Customer".into()],
                recipients: vec![Recipient {
                    name: "Zendesk".into(),
                    role: Some("processor".into()),
                }],
                international_transfers: vec![Transfer {
                    country: "United States".into(),
                    mechanism: Some("standard_clauses".into()),
                }],
                retention: Some("5 years".into()),
                ..Activity::default()
            })
            .await?;

            let ropa = export().await?;
            assert_eq!(ropa["controller"]["name"], "Acme");
            assert_eq!(ropa["dpo"]["email"], "dpo@acme.test");
            let activity = &ropa["activities"][0];
            assert_eq!(activity["legal_basis"], "contract");
            assert_eq!(activity["personal_data"][1]["column"], "health_notes");
            assert_eq!(activity["personal_data"][1]["category"], "sensitive");

            let en = privacy_policy(Locale::En, Some("/privacy/requests")).await?;
            assert!(en.contains("Acme is the controller"));
            assert!(en.contains("Answer &lt;tickets&gt;"), "escaped");
            assert!(en.contains("Performance of a contract (art. 7, V)"));
            assert!(en.contains("email, health notes (sensitive)"));
            assert!(en.contains("Zendesk (processor)"));
            assert!(en.contains("United States (standard contractual clauses)"));
            assert!(en.contains("href=\"mailto:dpo@acme.test\""));
            assert!(en.contains("href=\"/privacy/requests\""));

            let pt = privacy_policy(Locale::PtBr, None).await?;
            assert!(pt.contains("Execução de contrato (art. 7º, V)"));
            assert!(pt.contains("Zendesk (operador)"));
            assert!(pt.contains("fale com o nosso encarregado"));
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}
