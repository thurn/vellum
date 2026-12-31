// Generated from the card store by `just card header`: notes go below the end marker.
//! Samite Alchemist {3}{W}
//! Creature — Human Cleric, 0/2
//!
//! {W}{W}, {T}: Prevent the next 4 damage that would be dealt this turn to target creature you
//! control. Tap that creature. It doesn't untap during your next untap step.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SamiteAlchemist
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                prevent_next_damage(Recipients::Permanents(target()), 4),
                Effect::Tap(target()),
                Effect::Keyword(&KeywordEffect::NextTime(NextTime::SkipUntapOf {
                    objects: target(),
                    player: you(),
                })),
            ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Stop])
        .refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
