// Generated from the card store by `just card header`: notes go below the end marker.
//! Silver Shroud Costume {2}
//! Artifact — Equipment
//!
//! Flash
//! When this Equipment enters, attach it to target creature you control. That creature gains shroud
//! until end of turn. (It can't be the target of spells or abilities.)
//! Equipped creature can't be blocked.
//! Equip {3}
// End of the generated card header.
// Provisional (unread bebf807584c8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilverShroudCostume
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                attach(this(), target()),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::SHROUD)],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::AttachedTo),
            when: When::AsUsual,
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
