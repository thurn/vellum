// Generated from the card store by `just card header`: notes go below the end marker.
//! Malakir Bloodwitch {3}{B}{B}
//! Creature — Vampire Shaman, 4/4
//!
//! Flying, protection from white
//! When this creature enters, each opponent loses life equal to the number of Vampires you control.
//! You gain life equal to the life lost this way.
// End of the generated card header.
// Provisional (unread b88feb1bac4a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MalakirBloodwitch
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::WHITE,
            ))],
        }),
        when_enters(&sequence(&[
            Effect::LoseLife {
                player: each_opponent(),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Vampire),
                    Filter::Whose(&Players::You),
                ]))),
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::ThatMany,
            },
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Stop])])
    .card();
