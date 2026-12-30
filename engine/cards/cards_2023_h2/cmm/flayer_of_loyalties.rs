// Generated from the card store by `just card header`: notes go below the end marker.
//! Flayer of Loyalties {8}{C}{C}
//! Creature — Eldrazi, 10/10
//!
//! When you cast this spell, gain control of target creature until end of turn. Untap that
//! creature. Until end of turn, it has base power and toughness 10/10 and gains trample,
//! annihilator 2, and haste.
//! Annihilator 2 (Whenever this creature attacks, defending player sacrifices two permanents of
//! their choice.)
//! Trample
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlayerOfLoyalties
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(target(), &[Modification::Control], Duration::EndOfTurn),
                Effect::Untap(target()),
                modify(
                    target(),
                    &[
                        Modification::SetBasePt(&Amount::Fixed(10), &Amount::Fixed(10)),
                        Modification::AddKeywords(Keywords::TRAMPLE.union(Keywords::HASTE)),
                        Modification::grant(0),
                    ],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::annihilator(2),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .grants(&[Ability::annihilator(2)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
