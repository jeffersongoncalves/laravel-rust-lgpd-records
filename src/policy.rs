//! The privacy policy page, rendered from the records of processing activities.

use std::fmt::Write as _;

use serde_json::Value;

use crate::{ProcessingActivity, export};

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#039;")
}

/// Language of the privacy policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Locale {
    #[default]
    En,
    PtBr,
}

struct Text {
    title: &'static str,
    updated_at: &'static str,
    controller: &'static str,
    controller_text: &'static str,
    document: &'static str,
    contact: &'static str,
    dpo: &'static str,
    processing: &'static str,
    purpose: &'static str,
    legal_basis: &'static str,
    data: &'static str,
    sensitive: &'static str,
    data_subjects: &'static str,
    recipients: &'static str,
    transfers: &'static str,
    retention: &'static str,
    none: &'static str,
    rights: &'static str,
    rights_intro: &'static str,
    rights_list: [&'static str; 9],
    rights_request: &'static str,
    rights_contact: &'static str,
    anpd: &'static str,
    labels: &'static [(&'static str, &'static str)],
}

const EN: Text = Text {
    title: "Privacy policy",
    updated_at: "Last updated on :date.",
    controller: "Who is responsible for your data",
    controller_text: ":name is the controller of the personal data described in this policy.",
    document: "Registration number",
    contact: "Contact",
    dpo: "Data protection officer",
    processing: "How we process your data",
    purpose: "Purpose",
    legal_basis: "Legal basis",
    data: "Data",
    sensitive: "sensitive",
    data_subjects: "Whose data",
    recipients: "Shared with",
    transfers: "International transfer",
    retention: "Retention",
    none: "No processing activities registered yet.",
    rights: "Your rights",
    rights_intro: "Under the LGPD (art. 18) you can ask us, at any time and free of charge, for:",
    rights_list: [
        "Confirmation that we process your data",
        "Access to your data",
        "Correction of incomplete, inaccurate or outdated data",
        "Anonymization, blocking or deletion of unnecessary or excessive data, or data processed unlawfully",
        "Portability of your data to another provider",
        "Deletion of data processed with your consent",
        "Information about whom we share your data with",
        "Information about the possibility of not giving consent, and its consequences",
        "Revocation of your consent",
    ],
    rights_request: "Make a request",
    rights_contact: "To exercise your rights, contact our data protection officer.",
    anpd: "You can also file a complaint with the National Data Protection Authority (ANPD).",
    labels: &[
        ("consent", "Consent (art. 7, I)"),
        (
            "legal_obligation",
            "Compliance with a legal or regulatory obligation (art. 7, II)",
        ),
        (
            "public_policy",
            "Execution of public policies (art. 7, III)",
        ),
        ("research", "Studies by a research body (art. 7, IV)"),
        ("contract", "Performance of a contract (art. 7, V)"),
        (
            "exercise_of_rights",
            "Regular exercise of rights in legal proceedings (art. 7, VI)",
        ),
        (
            "life_protection",
            "Protection of life or physical safety (art. 7, VII)",
        ),
        ("health_protection", "Health protection (art. 7, VIII)"),
        ("legitimate_interest", "Legitimate interest (art. 7, IX)"),
        ("credit_protection", "Credit protection (art. 7, X)"),
        (
            "fraud_prevention",
            "Fraud prevention and data subject safety (art. 11, II, g)",
        ),
        ("processor", "processor"),
        ("controller", "controller"),
        ("public_authority", "public authority"),
        ("adequacy", "country with an adequate level of protection"),
        ("standard_clauses", "standard contractual clauses"),
        ("specific_clauses", "specific contractual clauses"),
        ("binding_corporate_rules", "binding corporate rules"),
        (
            "seals_certificates",
            "seals, certificates and codes of conduct",
        ),
        ("specific_consent", "specific consent"),
    ],
};

const PT_BR: Text = Text {
    title: "Política de privacidade",
    updated_at: "Última atualização em :date.",
    controller: "Quem é responsável pelos seus dados",
    controller_text: ":name é o controlador dos dados pessoais descritos nesta política.",
    document: "CNPJ/CPF",
    contact: "Contato",
    dpo: "Encarregado pelo tratamento de dados pessoais",
    processing: "Como tratamos seus dados",
    purpose: "Finalidade",
    legal_basis: "Base legal",
    data: "Dados",
    sensitive: "sensível",
    data_subjects: "Titulares",
    recipients: "Compartilhado com",
    transfers: "Transferência internacional",
    retention: "Retenção",
    none: "Nenhuma atividade de tratamento registrada ainda.",
    rights: "Seus direitos",
    rights_intro: "Pela LGPD (art. 18) você pode nos pedir, a qualquer momento e sem custo:",
    rights_list: [
        "Confirmação da existência de tratamento",
        "Acesso aos dados",
        "Correção de dados incompletos, inexatos ou desatualizados",
        "Anonimização, bloqueio ou eliminação de dados desnecessários, excessivos ou tratados em desconformidade com a LGPD",
        "Portabilidade dos dados a outro fornecedor",
        "Eliminação dos dados tratados com o seu consentimento",
        "Informação sobre com quem compartilhamos seus dados",
        "Informação sobre a possibilidade de não fornecer consentimento e sobre as consequências da negativa",
        "Revogação do consentimento",
    ],
    rights_request: "Fazer uma solicitação",
    rights_contact: "Para exercer seus direitos, fale com o nosso encarregado.",
    anpd: "Você também pode peticionar à Autoridade Nacional de Proteção de Dados (ANPD).",
    labels: &[
        ("consent", "Consentimento (art. 7º, I)"),
        (
            "legal_obligation",
            "Cumprimento de obrigação legal ou regulatória (art. 7º, II)",
        ),
        (
            "public_policy",
            "Execução de políticas públicas (art. 7º, III)",
        ),
        (
            "research",
            "Realização de estudos por órgão de pesquisa (art. 7º, IV)",
        ),
        ("contract", "Execução de contrato (art. 7º, V)"),
        (
            "exercise_of_rights",
            "Exercício regular de direitos em processo (art. 7º, VI)",
        ),
        (
            "life_protection",
            "Proteção da vida ou da incolumidade física (art. 7º, VII)",
        ),
        ("health_protection", "Tutela da saúde (art. 7º, VIII)"),
        ("legitimate_interest", "Legítimo interesse (art. 7º, IX)"),
        ("credit_protection", "Proteção do crédito (art. 7º, X)"),
        (
            "fraud_prevention",
            "Prevenção à fraude e segurança do titular (art. 11, II, g)",
        ),
        ("processor", "operador"),
        ("controller", "controlador"),
        ("public_authority", "autoridade pública"),
        ("adequacy", "país com grau de proteção adequado"),
        ("standard_clauses", "cláusulas-padrão contratuais"),
        ("specific_clauses", "cláusulas contratuais específicas"),
        ("binding_corporate_rules", "normas corporativas globais"),
        (
            "seals_certificates",
            "selos, certificados e códigos de conduta",
        ),
        ("specific_consent", "consentimento específico"),
    ],
};

impl Text {
    fn label<'a>(&self, key: &'a str) -> &'a str {
        self.labels
            .iter()
            .find(|(k, _)| *k == key)
            .map_or(key, |(_, label)| label)
    }
}

fn str_of(value: &Value) -> Option<&str> {
    value.as_str().filter(|text| !text.is_empty())
}

fn items(value: &Value) -> &[Value] {
    value.as_array().map_or(&[], Vec::as_slice)
}

/// `"name (label)"` for each item of a list of objects.
fn named(t: &Text, list: &Value, name: &str, extra: &str) -> String {
    items(list)
        .iter()
        .map(|item| {
            let base = item[name].as_str().unwrap_or_default().to_owned();
            match str_of(&item[extra]) {
                Some(key) => format!("{base} ({})", t.label(key)),
                None => base,
            }
        })
        .collect::<Vec<_>>()
        .join(", ")
}

fn dpo(out: &mut String, t: &Text, dpo: &Value) {
    let (name, email, phone) = (
        str_of(&dpo["name"]),
        str_of(&dpo["email"]),
        str_of(&dpo["phone"]),
    );
    if name.is_none() && email.is_none() {
        return;
    }
    let _ = write!(out, "<address class=\"lgpd-dpo\">{}:", escape(t.dpo));
    if let Some(name) = name {
        let _ = write!(out, " <span>{}</span>", escape(name));
    }
    if let Some(email) = email {
        let email = escape(email);
        let _ = write!(out, " &middot; <a href=\"mailto:{email}\">{email}</a>");
    }
    if let Some(phone) = phone {
        let digits: String = phone
            .chars()
            .filter(|c| c.is_ascii_digit() || *c == '+')
            .collect();
        let _ = write!(
            out,
            " &middot; <a href=\"tel:{digits}\">{}</a>",
            escape(phone)
        );
    }
    out.push_str("</address>");
}

fn entry(out: &mut String, term: &str, value: &str) {
    let _ = write!(out, "<dt>{}</dt><dd>{}</dd>", escape(term), escape(value));
}

/// The privacy policy as an HTML `<article class="lgpd-privacy-policy">`, built from the
/// records: controller and DPO, each activity, and the data subject rights (art. 18).
/// `rights_url` links to where requests are made; without it, the DPO is the contact.
///
/// # Errors
///
/// When the query fails.
pub async fn privacy_policy(locale: Locale, rights_url: Option<&str>) -> laravel::Result<String> {
    let t = match locale {
        Locale::En => &EN,
        Locale::PtBr => &PT_BR,
    };
    let ropa = export().await?;
    let updated_at = ProcessingActivity::query()
        .get()
        .await?
        .into_iter()
        .map(|activity| activity.updated_at)
        .max();

    let mut out = String::from("<article class=\"lgpd-privacy-policy\">");
    let _ = write!(out, "<h2>{}</h2>", escape(t.title));
    if let Some(at) = updated_at {
        let date = at.strftime("%d/%m/%Y").to_string();
        let _ = write!(
            out,
            "<p>{}</p>",
            escape(&t.updated_at.replace(":date", &date))
        );
    }

    let _ = write!(out, "<section><h3>{}</h3>", escape(t.controller));
    let controller = &ropa["controller"];
    if let Some(name) = str_of(&controller["name"]) {
        let _ = write!(
            out,
            "<p>{}</p>",
            escape(&t.controller_text.replace(":name", name))
        );
    }
    out.push_str("<ul>");
    for (label, key) in [(t.document, "document"), (t.contact, "contact")] {
        if let Some(value) = str_of(&controller[key]) {
            let _ = write!(out, "<li>{}: {}</li>", escape(label), escape(value));
        }
    }
    out.push_str("</ul>");
    dpo(&mut out, t, &ropa["dpo"]);
    out.push_str("</section>");

    let _ = write!(out, "<section><h3>{}</h3>", escape(t.processing));
    let activities = items(&ropa["activities"]);
    if activities.is_empty() {
        let _ = write!(out, "<p>{}</p>", escape(t.none));
    }
    for activity in activities {
        let _ = write!(
            out,
            "<section><h4>{}</h4><dl>",
            escape(activity["name"].as_str().unwrap_or_default())
        );
        entry(
            &mut out,
            t.purpose,
            activity["purpose"].as_str().unwrap_or_default(),
        );
        if let Some(basis) = str_of(&activity["legal_basis"]) {
            entry(&mut out, t.legal_basis, t.label(basis));
        }
        let mut data: Vec<String> = items(&activity["data_categories"])
            .iter()
            .filter_map(|c| c.as_str().map(str::to_owned))
            .collect();
        for row in items(&activity["personal_data"]) {
            let mut column = row["column"].as_str().unwrap_or_default().replace('_', " ");
            if row["category"].as_str() == Some("sensitive") {
                column = format!("{column} ({})", t.sensitive);
            }
            if !data.contains(&column) {
                data.push(column);
            }
        }
        if !data.is_empty() {
            entry(&mut out, t.data, &data.join(", "));
        }
        let subjects: Vec<&str> = items(&activity["data_subjects"])
            .iter()
            .filter_map(Value::as_str)
            .collect();
        if !subjects.is_empty() {
            entry(&mut out, t.data_subjects, &subjects.join(", "));
        }
        if !items(&activity["recipients"]).is_empty() {
            entry(
                &mut out,
                t.recipients,
                &named(t, &activity["recipients"], "name", "role"),
            );
        }
        if !items(&activity["international_transfers"]).is_empty() {
            entry(
                &mut out,
                t.transfers,
                &named(
                    t,
                    &activity["international_transfers"],
                    "country",
                    "mechanism",
                ),
            );
        }
        if let Some(retention) = str_of(&activity["retention"]) {
            entry(&mut out, t.retention, retention);
        }
        out.push_str("</dl></section>");
    }
    out.push_str("</section>");

    let _ = write!(
        out,
        "<section><h3>{}</h3><p>{}</p><ul>",
        escape(t.rights),
        escape(t.rights_intro)
    );
    for right in t.rights_list {
        let _ = write!(out, "<li>{}</li>", escape(right));
    }
    out.push_str("</ul>");
    match rights_url {
        Some(url) => {
            let _ = write!(
                out,
                "<p><a href=\"{}\">{}</a></p>",
                escape(url),
                escape(t.rights_request)
            );
        }
        None => {
            let _ = write!(out, "<p>{}</p>", escape(t.rights_contact));
        }
    }
    let _ = write!(out, "<p>{}</p></section></article>", escape(t.anpd));
    Ok(out)
}
