// Generated from the card store by `just card header`: notes go below the end marker.
//! Marrow-Gnawer {3}{B}{B}
//! Legendary Creature — Rat Rogue, 2/3
//!
//! All Rats have fear.
//! {T}, Sacrifice a Rat: Create X 1/1 black Rat creature tokens, where X is the number of Rats you
//! control.
// End of the generated card header.
// Provisional (unread abd14fccf0fc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Marrow-Gnawer
static RAT: CardDef = Token::RatToken.card();

pub static CARD: CardDef = Printed::MarrowGnawer
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Subtype(Subtype::Rat)),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FEAR)],
        }),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Subtype(Subtype::Rat)),
        ]))
        .where_x()
        .effect(&create_tokens_arriving(
            you(),
            &RAT,
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Rat),
                Filter::Whose(&Players::You),
            ]))),
            Arrival::NONE,
        )),
    ])
    .card()
    .creating(&[&RAT]);
