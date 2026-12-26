// Generated from the card store by `just card header`: notes go below the end marker.
//! Surtland Elementalist {5}{U}{U}
//! Creature — Giant Wizard, 8/8
//!
//! As an additional cost to cast this spell, reveal a Giant card from your hand or pay {2}.
//! Whenever this creature attacks, you may cast an instant or sorcery spell from your hand without
//! paying its mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SurtlandElementalist
    .additional_cost(&[CostPart::OneOf(&[
        Cost::part(&CostPart::reveal(Filter::Subtype(Subtype::Giant))),
        Cost::mana(ManaCost::generic(2)),
    ])])
    .abilities(&[whenever_attacks(&may_cast_on(
        you(),
        cards_in(Zone::Hand, &you(), Filter::Any),
        &CastTerms::FREE.spells(&Filter::AnyOf(&[
            Filter::Types(Types::INSTANT),
            Filter::Types(Types::SORCERY),
        ])),
    ))])
    .card();
