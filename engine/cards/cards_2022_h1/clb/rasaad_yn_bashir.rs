// Generated from the card store by `just card header`: notes go below the end marker.
//! Rasaad yn Bashir {2}{W}
//! Legendary Creature — Human Monk, 0/3
//!
//! Each creature you control assigns combat damage equal to its toughness rather than its power.
//! Whenever Rasaad yn Bashir attacks, if you have the initiative, double the toughness of each
//! creature you control until end of turn.
//! Choose a Background (You can have a Background as a second commander.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RasaadYnBashir
    .abilities(&[
        Ability::rule_change(&assigns_combat_damage(
            permanents(creature_you_control()),
            Assigns::Toughness,
        )),
        Ability::triggered(&Trigger::ATTACKS)
            .only_if(&Condition::Holds(
                Players::You,
                PlayerDesignation::Initiative,
            ))
            .effect(&modify(
                permanents(creature_you_control()),
                &[Modification::MultiplyPt {
                    factor: 2,
                    power: false,
                    toughness: true,
                }],
                Duration::EndOfTurn,
            )),
        Ability::commander_keyword(CommanderKeyword::ChooseABackground),
    ])
    .card();
