// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Caltrops {1}{W}
//! Creature — Wall, 2/1
//!
//! Defender (This creature can't attack.)
//! Whenever this creature blocks a creature, if at least one other Wall creature is blocking that
//! creature and no non-Wall creatures are blocking that creature, this creature gains banding until
//! end of turn. (If any creatures with banding you control are blocking a creature, you divide that
//! creature's combat damage, not its controller, among any of the creatures it's being blocked by.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ONLY_WALLS_BLOCK_IT: Condition = Condition::All(&[
    Condition::Compare(
        Amount::Count(&Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Wall),
            Filter::InCombatWith(CombatSide::Blocking, &Objects::TriggeredOn),
        ])))),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ),
    Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Subtype(Subtype::Wall)),
            Filter::InCombatWith(CombatSide::Blocking, &Objects::TriggeredOn),
        ]))),
        Comparison::Equal,
        Amount::Fixed(0),
    ),
]);

pub static CARD: CardDef = Printed::WallOfCaltrops
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::triggered(&const { Trigger::blocks_a(&Filter::Types(Types::CREATURE)) })
            .only_if(&ONLY_WALLS_BLOCK_IT)
            .effect(&modify(
                this(),
                &[Modification::AddKeywords(Keywords::BANDING)],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
