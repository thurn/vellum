// Generated from the card store by `just card header`: notes go below the end marker.
//! Malicious Affliction {B}{B}
//! Instant
//!
//! Morbid — When you cast this spell, if a creature died this turn, you may copy Malicious
//! Affliction and may choose a new target for the copy.
//! Destroy target nonblack creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const A_CREATURE_DIED: Condition = Condition::Compare(
    Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::MaliciousAffliction
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .only_if(&A_CREATURE_DIED)
            .effect(&may(you(), &copy_spell(Objects::TriggeredOn))),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Colors(Colors::BLACK)),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .flavor_words(&[FlavorWord::new(0, "Morbid")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
