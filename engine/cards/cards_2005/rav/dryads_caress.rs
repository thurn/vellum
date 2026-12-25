// Generated from the card store by `just card header`: notes go below the end marker.
//! Dryad's Caress {4}{G}{G}
//! Instant
//!
//! You gain 1 life for each creature on the battlefield. If {W} was spent to cast this spell, untap
//! all creatures you control.
// End of the generated card header.
// Provisional (unread 433fd585200e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DryadsCaress
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::GainLife {
            player: you(),
            amount: Amount::Count(&permanents(Filter::Types(Types::CREATURE))),
        },
        if_then(
            Condition::SpentMana(mana("{W}")),
            &Effect::Untap(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
        ),
    ]))])
    .card();
