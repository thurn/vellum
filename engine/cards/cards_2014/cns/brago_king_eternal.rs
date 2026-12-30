// Generated from the card store by `just card header`: notes go below the end marker.
//! Brago, King Eternal {2}{W}{U}
//! Legendary Creature — Spirit Noble, 2/4
//!
//! Flying
//! Whenever Brago deals combat damage to a player, exile any number of target nonland permanents
//! you control, then return those cards to the battlefield under their owner's control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BragoKingEternal
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(&TargetSpec::up_to(
                u8::MAX,
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&sequence(&[
                exile(target()),
                put_onto_battlefield(&onto_battlefield(those())),
            ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then])
        .refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();
