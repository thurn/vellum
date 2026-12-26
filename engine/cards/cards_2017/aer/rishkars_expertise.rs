// Generated from the card store by `just card header`: notes go below the end marker.
//! Rishkar's Expertise {4}{G}{G}
//! Sorcery
//!
//! Draw cards equal to the greatest power among creatures you control.
//! You may cast a spell with mana value 5 or less from your hand without paying its mana cost.
// End of the generated card header.
// Provisional (unread a890b797138c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RishkarsExpertise
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Draw {
            player: you(),
            count: Amount::Greatest(
                Stat::Power,
                &permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
            ),
        },
        may_cast_free(you(), cards_in(Zone::Hand, &you(), mana_value_at_most(5))),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
