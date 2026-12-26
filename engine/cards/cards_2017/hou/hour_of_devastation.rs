// Generated from the card store by `just card header`: notes go below the end marker.
//! Hour of Devastation {3}{R}{R}
//! Sorcery
//!
//! All creatures lose indestructible until end of turn. Hour of Devastation deals 5 damage to each
//! creature and each non-Bolas planeswalker.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HourOfDevastation
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::LoseKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        ),
        Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Not(&Filter::Subtype(Subtype::Bolas)),
                ]),
            ]))),
            amount: Amount::Fixed(5),
        },
    ]))])
    .card();
