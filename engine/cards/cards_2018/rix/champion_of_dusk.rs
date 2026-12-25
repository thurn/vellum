// Generated from the card store by `just card header`: notes go below the end marker.
//! Champion of Dusk {3}{B}{B}
//! Creature — Vampire Knight, 4/4
//!
//! When this creature enters, you draw X cards and you lose X life, where X is the number of
//! Vampires you control.
// End of the generated card header.
// Provisional (unread 113fdcecab2c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChampionOfDusk
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .effect(&sequence(&[
            Effect::Draw {
                player: you(),
                count: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Vampire),
                    Filter::Whose(&Players::You),
                ]))),
            },
            Effect::LoseLife {
                player: you(),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Vampire),
                    Filter::Whose(&Players::You),
                ]))),
            },
        ]))])
    .wordings(&[Wording::of(0).says_you().joined(&[Join::And])])
    .card();
