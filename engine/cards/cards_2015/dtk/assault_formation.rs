// Generated from the card store by `just card header`: notes go below the end marker.
//! Assault Formation {1}{G}
//! Enchantment
//!
//! Each creature you control assigns combat damage equal to its toughness rather than its power.
//! {G}: Target creature with defender can attack this turn as though it didn't have defender.
//! {2}{G}: Creatures you control get +0/+1 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AssaultFormation
    .abilities(&[
        Ability::rule_change(&assigns_combat_damage(
            Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]),
            },
            Assigns::Toughness,
        )),
        Ability::activated(Cost::mana(mana("{G}")))
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Keywords(Keywords::DEFENDER),
            ])))
            .effect(&change_rule(
                &attack_despite_defender(target()),
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::mana(mana("{2}{G}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(0, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
