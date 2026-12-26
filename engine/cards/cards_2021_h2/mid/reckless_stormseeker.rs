// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Stormseeker {2}{R}
//! Creature — Human Werewolf, 2/3
//!
//! At the beginning of combat on your turn, target creature you control gets +1/+0 and gains haste
//! until end of turn.
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Storm-Charged Slasher
//! Creature — Werewolf, 3/4
//!
//! At the beginning of combat on your turn, target creature you control gets +2/+0 and gains
//! trample and haste until end of turn.
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.
// Provisional (unread b6e1a9b3433b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::RecklessStormseeker,
    PrintedShape::RecklessStormseeker,
    &[
        Printed::RecklessStormseeker.abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
                .target(&TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ))
                .effect(&modify(
                    target(),
                    &[
                        Modification::ModifyPt(1, 0),
                        Modification::AddKeywords(Keywords::HASTE),
                    ],
                    Duration::EndOfTurn,
                )),
            Ability::daybound(),
        ]),
        Printed::StormChargedSlasher.abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
                .target(&TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ))
                .effect(&modify(
                    target(),
                    &[
                        Modification::ModifyPt(2, 0),
                        Modification::AddKeywords(Keywords::TRAMPLE.union(Keywords::HASTE)),
                    ],
                    Duration::EndOfTurn,
                )),
            Ability::nightbound(),
        ]),
    ],
);
