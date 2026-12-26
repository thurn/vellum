// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant Opportunity {2}{G}
//! Sorcery
//!
//! You may sacrifice two Foods. If you do, create a 7/7 green Giant creature token. Otherwise,
//! create three Food tokens. (They're artifacts with "{2}, {T}, Sacrifice this token: You gain 3
//! life.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

static GIANT: CardDef = Token::GiantToken.card();

pub static CARD: CardDef = Printed::GiantOpportunity
    .abilities(&[Ability::spell().effect(&sequence(&[
        may_pay_cost(
            you(),
            Cost::of_parts(&[CostPart::sacrifice_n(Filter::Subtype(Subtype::Food), 2)]),
        ),
        if_else(
            if_you_do(),
            &create_tokens(you(), &GIANT, 1),
            &create_tokens(you(), &FOOD, 3),
        ),
    ]))])
    .card()
    .creating(&[&GIANT, &FOOD]);
