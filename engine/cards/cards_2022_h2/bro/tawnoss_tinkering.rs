// Generated from the card store by `just card header`: notes go below the end marker.
//! Tawnos's Tinkering {3}{G}
//! Instant
//!
//! Put two +1/+1 counters on target artifact, creature, or land you control. Untap that permanent.
//! If it isn't a creature, it becomes a 0/0 creature in addition to its other types.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TawnossTinkering
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ]),
        ))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 2),
            Effect::Untap(target()),
            if_then(
                Condition::Not(&Condition::Is(target(), Filter::Types(Types::CREATURE))),
                &modify(
                    target(),
                    &[
                        Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(0)),
                        Modification::AddTypes(Types::CREATURE),
                    ],
                    Duration::Indefinite,
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::Stop]).refers(&[
        (0, Reference::That(ReferenceNoun::Permanent)),
        (1, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
