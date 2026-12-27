// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Resurgence {2}{W}
//! Creature — Wall, 0/6
//!
//! Defender
//! When this creature enters, you may put three +1/+1 counters on target land you control. If you
//! do, that land becomes a 0/0 Elemental creature with haste that's still a land.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfResurgence
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            may(you(), &add_counters(target(), CounterKind::PlusOne, 3)),
            if_then(
                Condition::Did,
                &modify(
                    target(),
                    &[
                        Modification::AddTypes(Types::CREATURE),
                        // "That's still a land": it keeps its other types and subtypes (see
                        // CR 205.1b).
                        Modification::AddSubtype(Subtype::Elemental),
                        Modification::AddKeywords(Keywords::HASTE),
                        Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(0)),
                    ],
                    Duration::Indefinite,
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Land))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
