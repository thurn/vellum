// Generated from the card store by `just card header`: notes go below the end marker.
//! Proficient Pyrodancer {2}{R}
//! Creature — Human Performer, 2/3
//!
//! When this creature enters, you may put an art sticker on a nonland permanent you own.
//! {2}{R}: Another target creature with an art sticker on it gets +2/+0 and gains menace until end
//! of turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProficientPyrodancer
    .abilities(&[
        when_enters(&may_put_sticker_of(
            StickerKind::Art,
            nonland_permanent_you_own(),
        )),
        Ability::activated(Cost::mana(mana("{2}{R}")))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Stickered(Some(StickerKind::Art)),
                    ]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[
                    Modification::ModifyPt(2, 0),
                    Modification::AddKeywords(Keywords::MENACE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();
