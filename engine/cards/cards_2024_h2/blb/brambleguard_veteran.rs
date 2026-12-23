// Generated from the card store by `just card header`: notes go below the end marker.
//! Brambleguard Veteran {1}{G}{G}
//! Creature — Raccoon Warrior, 3/4
//!
//! Whenever you expend 4, Raccoons you control get +1/+1 and gain vigilance until end of turn. (You
//! expend 4 as you spend your fourth total mana to cast spells during a turn.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrambleguardVeteran
    .abilities(&[
        Ability::triggered(&Trigger::expends(Players::You, 4)).effect(&modify(
            permanents(Filter::All(&[Filter::Subtype(Subtype::Raccoon), yours()])),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
