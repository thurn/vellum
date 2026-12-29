// Generated from the card store by `just card header`: notes go below the end marker.
//! Felothar the Steadfast {1}{W}{B}{G}
//! Legendary Creature — Human Warrior, 0/5
//!
//! Each creature you control assigns combat damage equal to its toughness rather than its power.
//! Creatures you control can attack as though they didn't have defender.
//! {3}, {T}, Sacrifice another creature: Draw cards equal to the sacrificed creature's toughness,
//! then discard cards equal to its power.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FelotharTheSteadfast
    .abilities(&[
        Ability::rule_change(&assigns_combat_damage(
            permanents(creature_you_control()),
            Assigns::Toughness,
        )),
        Ability::rule_change(&attack_despite_defender(permanents(creature_you_control()))),
        Ability::activated(Cost::of(
            mana("{3}"),
            &[CostPart::TAP, CostPart::sacrifice_another(creature())],
        ))
        .effect(&sequence(&[
            Effect::Draw {
                player: Players::You,
                count: Amount::Toughness(Objects::Paid(CostAction::Sacrifice)),
            },
            Effect::Discard {
                player: Players::You,
                count: Amount::Power(Objects::Paid(CostAction::Sacrifice)),
            },
        ])),
    ])
    .card();
