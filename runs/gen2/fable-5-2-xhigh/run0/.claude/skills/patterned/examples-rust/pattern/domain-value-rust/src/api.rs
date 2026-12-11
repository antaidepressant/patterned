use serde::{Deserialize, Serialize};
use serde_with::serde_as;

use crate::{
    euro::Euro,
    format::{Canonical, Serde, View, Viewable, euro::Decimal, iban::Print},
    iban::Iban,
};

// HINT: an example domain struct; the project defines its own
pub struct Payment {
    pub amount: Euro,
    pub fees: Vec<Euro>,
    pub iban: Iban,
}

// HINT: an example input DTO of an API; the project defines its own DTOs
#[serde_as]
#[derive(Deserialize)]
pub struct PaymentRequest {
    #[serde_as(as = "Serde<Decimal>")]
    amount: Euro,
    #[serde_as(as = "Vec<Serde<Decimal>>")]
    fees: Vec<Euro>,
    #[serde_as(as = "Serde<Print>")]
    iban: Iban,
}

// HINT: an example output DTO of an API; the project defines its own DTOs
#[serde_as]
#[derive(Serialize)]
pub struct PaymentResponse {
    #[serde_as(as = "Serde<Decimal>")]
    amount: Euro,
    #[serde_as(as = "Vec<Serde<Decimal>>")]
    fees: Vec<Euro>,
    #[serde_as(as = "Serde<Canonical>")]
    iban: Iban,
}

// HINT: an example output DTO of an API that borrows from the domain struct; the project defines its own DTOs
#[serde_as]
#[derive(Serialize)]
pub struct PaymentResponseView<'a> {
    amount: View<'a, Euro, Decimal>,
    #[serde_as(as = "&[Serde<Decimal>]")]
    fees: &'a [Euro],
    iban: View<'a, Iban, Canonical>,
}

impl From<PaymentRequest> for Payment {
    fn from(request: PaymentRequest) -> Self {
        Self {
            amount: request.amount,
            fees: request.fees,
            iban: request.iban,
        }
    }
}

impl From<Payment> for PaymentResponse {
    fn from(payment: Payment) -> Self {
        Self {
            amount: payment.amount,
            fees: payment.fees,
            iban: payment.iban,
        }
    }
}

impl<'a> From<&'a Payment> for PaymentResponseView<'a> {
    fn from(payment: &'a Payment) -> Self {
        Self {
            amount: payment.amount.view(Decimal),
            fees: &payment.fees,
            iban: payment.iban.view(Canonical),
        }
    }
}
