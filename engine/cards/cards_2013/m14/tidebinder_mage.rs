// Generated from the card store by `just card header`: notes go below the end marker.
//! Tidebinder Mage {U}{U}
//! Creature — Merfolk Wizard, 2/2
//!
//! When this creature enters, tap target red or green creature an opponent controls. That creature
//! doesn't untap during its controller's untap step for as long as you control this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TidebinderMage
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::AnyOf(&[Filter::Colors(Colors::RED), Filter::Colors(Colors::GREEN)]),
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::UntapInUntapStep(target()),
                    when: When::Never,
                },
                Duration::WhileSource(SourceBound::YOU_CONTROL),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
        (3, Reference::Name),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
