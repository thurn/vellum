// Generated from the card store by `just card header`: notes go below the end marker.
//! Gornog, the Red Reaper {2}{R}
//! Legendary Creature — Minotaur Warrior, 2/3
//!
//! Haste
//! Cowards can't block Warriors.
//! Whenever one or more Warriors you control attack a player, target creature that player controls
//! becomes a Coward.
//! Attacking Warriors you control get +X/+0, where X is the number of Cowards your opponents
//! control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GornogTheRedReaper
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::rule_change(&blocked_by(
            permanents(Filter::Subtype(Subtype::Warrior)),
            BlockedBy::Matching(&Filter::Subtype(Subtype::Coward)),
        )),
        Ability::triggered(
            &const {
                Trigger::attack_with(
                    Players::You,
                    Filter::Subtype(Subtype::Warrior),
                    Declared::ANY.at_player(),
                )
            },
        )
        .target(&TargetSpec::creature().that_player_controls())
        .effect(&modify(
            target(),
            &[Modification::SetSubtype(Subtype::Coward)],
            Duration::Indefinite,
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Attacking,
                Filter::Subtype(Subtype::Warrior),
            ])),
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Coward),
                    Filter::Whose(&Players::EachOpponent),
                ]))),
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
        })
        .where_x(),
    ])
    .card();
