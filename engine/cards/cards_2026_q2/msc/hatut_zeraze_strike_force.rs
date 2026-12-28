// Generated from the card store by `just card header`: notes go below the end marker.
//! Hatut Zeraze Strike Force {3}{W}
//! Creature — Human Spy Warrior, 2/2
//!
//! When you cast this spell, copy it for each time you've cast your commander from the command zone
//! this game.
//! When this creature enters, destroy up to one target artifact or enchantment.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HatutZerazeStrikeForce
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&Effect::CopySpell {
                spells: this(),
                count: Amount::CommanderCasts(you()),
                except: None,
                new_targets: false,
                controller: you(),
            }),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
