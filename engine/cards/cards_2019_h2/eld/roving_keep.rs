// Generated from the card store by `just card header`: notes go below the end marker.
//! Roving Keep {7}
//! Artifact Creature — Wall, 5/7
//!
//! Defender
//! {7}: This creature gets +2/+0 and gains trample until end of turn. It can attack this turn as
//! though it didn't have defender.
// End of the generated card header.
// Provisional (unread c5dc52c261cc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RovingKeep
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{7}"))).effect(&sequence(&[
            modify(
                this(),
                &[
                    Modification::ModifyPt(2, 0),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            ),
            Effect::ChangeRule {
                rule: &attack_despite_defender(Objects::This),
                duration: Duration::EndOfTurn,
            },
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
