// SPDX-License-Identifier: AGPL-3.0-or-later
use crate::{contracts::Registration, valid_code, valid_text};
use laravel::db;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Address {
    pub street: String,
    pub city: String,
    pub postal_code: Option<String>,
    pub country: String,
}

impl Address {
    fn valid(&self) -> bool {
        valid_text(&self.street, 200)
            && valid_text(&self.city, 100)
            && self.postal_code.as_deref().is_none_or(|p| valid_text(p, 24))
            && self.country.len() == 2
            && self.country.bytes().all(|b| b.is_ascii_uppercase())
    }
}

#[derive(Deserialize, Serialize, PartialEq, Eq, Clone, Copy)]
#[serde(deny_unknown_fields)]
pub struct PaymentTerms {
    pub net_days: i32,
}

#[derive(Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct PartnerData {
    pub code: String,
    pub name: String,
    pub customer: Option<PaymentTerms>,
    pub supplier: Option<PaymentTerms>,
    pub billing: Option<Address>,
    pub shipping: Option<Address>,
}

impl PartnerData {
    fn valid(&self) -> bool {
        valid_code(&self.code)
            && valid_text(&self.name, 200)
            && (self.customer.is_some() || self.supplier.is_some())
            && [self.customer, self.supplier]
                .into_iter()
                .flatten()
                .all(|t| (0..=9999).contains(&t.net_days))
            && [self.billing.as_ref(), self.shipping.as_ref()]
                .into_iter()
                .flatten()
                .all(Address::valid)
    }
}

#[derive(Serialize)]
pub struct Partner {
    pub id: Uuid,
    pub company_id: Uuid,
    #[serde(flatten)]
    pub data: PartnerData,
    pub lock_version: i32,
}

pub async fn partner(company: Uuid, code: &str) -> laravel::Result<Partner> {
    let rows = db::query!(
        "SELECT p.id,p.name,p.customer_days,p.supplier_days,p.lock_version,
        a.kind,a.street,a.city,a.postal_code,a.country FROM md_partners p
        LEFT JOIN md_partner_addresses a ON a.company_id=p.company_id AND a.partner_id=p.id
        WHERE p.company_id={company} AND p.code={code}"
    )
    .select()
    .await?;
    let row = rows.first().ok_or_else(|| laravel::abort(404))?;
    let mut data = PartnerData {
        code: code.to_owned(),
        name: row.try_get("name")?,
        customer: row
            .try_get::<Option<i32>>("customer_days")?
            .map(|net_days| PaymentTerms { net_days }),
        supplier: row
            .try_get::<Option<i32>>("supplier_days")?
            .map(|net_days| PaymentTerms { net_days }),
        billing: None,
        shipping: None,
    };
    for address in &rows {
        let slot = match address.try_get::<Option<String>>("kind")?.as_deref() {
            Some("billing") => &mut data.billing,
            Some("shipping") => &mut data.shipping,
            None => continue,
            _ => return Err(laravel::Error::msg("masterdata.invalid_address_kind")),
        };
        *slot = Some(Address {
            street: address.try_get("street")?,
            city: address.try_get("city")?,
            postal_code: address.try_get("postal_code")?,
            country: address.try_get("country")?,
        });
    }
    Ok(Partner {
        id: row.try_get("id")?,
        company_id: company,
        data,
        lock_version: row.try_get("lock_version")?,
    })
}

pub async fn register_partner(
    tx: &mut db::Transaction<'_>,
    company: Uuid,
    data: &PartnerData,
    key: Uuid,
) -> laravel::Result<Registration> {
    if key.is_nil() || !data.valid() {
        return Err(laravel::abort(422));
    }
    let code = data.code.as_str();
    let name = data.name.as_str();
    let customer = data.customer.map(|t| t.net_days);
    let supplier = data.supplier.map(|t| t.net_days);
    let inserted = db::query!(
        tx,
        "INSERT INTO md_partners(company_id,code,name,customer_days,supplier_days,creation_key)
        VALUES({company},{code},{name},{customer},{supplier},{key}) ON CONFLICT DO NOTHING RETURNING id"
    )
    .scalar::<Uuid>()
    .await?;
    let Some(id) = inserted else {
        let existing = db::query!(
            tx,
            "SELECT id FROM md_partners WHERE company_id={company} AND code={code} AND creation_key={key}"
        )
        .scalar::<Uuid>()
        .await?
        .ok_or_else(|| laravel::abort(409))?;
        if partner(company, code).await?.data != *data {
            return Err(laravel::abort(409));
        }
        return Ok(Registration::Replayed(existing));
    };
    for (kind, address) in [("billing", &data.billing), ("shipping", &data.shipping)] {
        let Some(address) = address else {
            continue;
        };
        let street = address.street.as_str();
        let city = address.city.as_str();
        let postal = address.postal_code.as_deref();
        let country = address.country.as_str();
        db::query!(
            tx,
            "INSERT INTO md_partner_addresses(company_id,partner_id,kind,street,city,postal_code,country)
            VALUES({company},{id},{kind},{street},{city},{postal},{country})"
        )
        .statement()
        .await?;
    }
    Ok(Registration::Created(id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roles_distinguish_due_now_from_unassigned() {
        let mut data = PartnerData {
            code: "BP01".into(),
            name: "Partner".into(),
            customer: None,
            supplier: None,
            billing: None,
            shipping: None,
        };
        assert!(!data.valid());
        data.customer = Some(PaymentTerms { net_days: 0 });
        assert!(data.valid());
        for invalid in [-1, 10000] {
            data.supplier = Some(PaymentTerms { net_days: invalid });
            assert!(!data.valid());
        }
        data.supplier = Some(PaymentTerms { net_days: 30 });
        assert!(data.valid());
        data.code = "bad code".into();
        assert!(!data.valid());
    }

    #[test]
    fn address_validation_rejects_malformed_country_and_empty_fields() {
        let mut address = Address {
            street: "Main".into(),
            city: "Bandung".into(),
            postal_code: None,
            country: "ID".into(),
        };
        assert!(address.valid());
        for invalid in ["id", "IDN", "1A", ""] {
            address.country = invalid.into();
            assert!(!address.valid());
        }
        address.country = "ID".into();
        address.postal_code = Some(" ".into());
        assert!(!address.valid());
        address.postal_code = Some("00123".into());
        address.street = "\n".into();
        assert!(!address.valid());
    }
}
