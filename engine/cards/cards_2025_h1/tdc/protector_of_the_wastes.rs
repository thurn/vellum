// Generated from the card store by `just card header`: notes go below the end marker.
//! Protector of the Wastes {4}{W}{W}
//! Creature — Dragon, 5/5
//!
//! Flying
//! When this creature enters or becomes monstrous, exile up to two target artifacts and/or
//! enchantments controlled by different players.
//! {4}{W}: Monstrosity 3. (If this creature isn't monstrous, put three +1/+1 counters on it and it
//! becomes monstrous.)
// End of the generated card header.
// Provisional (unread 30260e750804, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = exile(target());

pub static CARD: CardDef = Printed::ProtectorOfTheWastes
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::up_to(
                    2,
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::ENCHANTMENT),
                    ]),
                )
                .different(Quality::Controller),
            )
            .effect(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::BECOMES_MONSTROUS)
            .target(
                &TargetSpec::up_to(
                    2,
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::ENCHANTMENT),
                    ]),
                )
                .different(Quality::Controller),
            )
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
        Ability::activated(Cost::mana(mana("{4}{W}"))).effect(&monstrosity(3)),
    ])
    .card();
