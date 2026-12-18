// SPDX-License-Identifier: AGPL-3.0-or-later
//! S9: Inertia + React page with a decimal field, scoped to the request's tenant.
use laravel::context;
use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::numeric::Decimal;
use laravel::prelude::*;

pub async fn index() -> laravel::Result<Page> {
    let tenant: Option<String> = context::get("tenant");
    let rows = db::query!("SELECT number, amount, currency_code FROM spike_invoices ORDER BY number").select().await?;
    let mut invoices = Vec::new();
    for row in rows {
        let amount: Decimal = row.try_get("amount")?;
        let number: String = row.try_get("number")?;
        let currency: String = row.try_get("currency_code")?;
        invoices.push(serde_json::json!({ "number": number, "amount": amount, "currency": currency }));
    }
    Ok(inertia::render("Spike/Invoices", props! { tenant => tenant.unwrap_or_default(), invoices => invoices }))
}

#[laravel::input]
#[validate(anyone)]
pub struct NewInvoice {
    #[validate(required, max_length(30))]
    number: String,
    /// Kept as text end to end; validated as a decimal with up to 4 places, parsed server-side.
    #[validate(required, decimal(0, 4))]
    amount: String,
}

pub async fn store(Valid(input): Valid<NewInvoice>) -> laravel::Result<Redirect> {
    let number = input.number.trim().to_owned();
    let amount: Decimal = input.amount.trim().parse().map_err(|_| laravel::abort_with(422, "amount must be a decimal number"))?;
    let id = uuid::Uuid::now_v7().to_string();
    db::query!("INSERT INTO spike_invoices (id, number, amount, currency_code) VALUES ({id}::uuid, {number}, {amount}, 'IDR')")
        .statement()
        .await?;
    Ok(Redirect::to("/spike/invoices"))
}
