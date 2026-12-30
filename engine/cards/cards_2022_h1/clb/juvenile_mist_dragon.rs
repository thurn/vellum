// Generated from the card store by `just card header`: notes go below the end marker.
//! Juvenile Mist Dragon {3}{U}{U}
//! Creature — Dragon, 4/3
//!
//! Flying
//! Confounding Clouds — When this creature enters, for each opponent, tap up to one target creature
//! that player controls. Each of those creatures doesn't untap during its controller's next untap
//! step.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JuvenileMistDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(
            &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                .for_each_opponent(),
        )
        .effect(&sequence(&[
            Effect::Tap(target()),
            skip_next_untap(target()),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .flavor_words(&[FlavorWord::new(0, "Confounding Clouds")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
