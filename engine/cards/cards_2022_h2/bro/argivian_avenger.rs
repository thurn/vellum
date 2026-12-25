// Generated from the card store by `just card header`: notes go below the end marker.
//! Argivian Avenger {6}
//! Artifact Creature — Shapeshifter, 5/5
//!
//! {1}: Until end of turn, this creature gets -1/-1 and gains your choice of flying, vigilance,
//! deathtouch, or haste.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArgivianAvenger
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}"))).effect(&sequence(&[
            modify(
                this(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            ),
            modify_by_choice(
                this(),
                &[
                    Modification::AddKeywords(Keywords::FLYING),
                    Modification::AddKeywords(Keywords::VIGILANCE),
                    Modification::AddKeywords(Keywords::DEATHTOUCH),
                    Modification::AddKeywords(Keywords::HASTE),
                ],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
