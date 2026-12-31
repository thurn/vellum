// Generated from the card store by `just card header`: notes go below the end marker.
//! Mob Mentality {R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has trample.
//! Whenever all non-Wall creatures you control attack, enchanted creature gets +X/+0 until end of
//! turn, where X is the number of attacking creatures.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NON_WALL: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Not(&Filter::Subtype(Subtype::Wall)),
]);

const NON_WALLS_ATTACK: Trigger =
    Trigger::attack_with(Players::You, NON_WALL, Declared::at_least(1));

static NONE_STAYS_BACK: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        NON_WALL,
        Filter::Whose(&Players::You),
        Filter::Not(&Filter::Attacking),
    ]))),
    Comparison::AtMost,
    Amount::Fixed(0),
);

pub static CARD: CardDef = Printed::MobMentality
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
        NON_WALLS_ATTACK
            .while_(&NONE_STAYS_BACK)
            .where_x()
            .effect(&modify(
                Objects::AttachedTo,
                &[Modification::plus_pt_by(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Attacking,
                    ]))),
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
