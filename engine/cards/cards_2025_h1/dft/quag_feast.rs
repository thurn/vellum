// Generated from the card store by `just card header`: notes go below the end marker.
//! Quag Feast {1}{B}
//! Sorcery
//!
//! Choose target creature, planeswalker, or Vehicle. Mill two cards, then destroy the chosen
//! permanent if its mana value is less than or equal to the number of cards in your graveyard.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::QuagFeast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                creature(),
                Filter::Types(Types::PLANESWALKER),
                Filter::Subtype(Subtype::Vehicle),
            ]),
        ))
        .effect(&sequence(&[
            mill(you(), 2),
            if_then(
                Condition::Compare(
                    Amount::ManaValue(target()),
                    Comparison::AtMost,
                    Amount::Count(&cards_in(Zone::Graveyard, &you(), Filter::Any)),
                ),
                &destroy(target()),
            ),
        ]))])
    .card();
