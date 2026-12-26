// Generated from the card store by `just card header`: notes go below the end marker.
//! Kefnet's Last Word {2}{U}{U}
//! Sorcery
//!
//! Gain control of target artifact, creature, or enchantment. Lands you control don't untap during
//! your next untap step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KefnetsLastWord
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::Indefinite),
            Effect::Keyword(&KeywordEffect::NextTime(NextTime::KeepTapped(
                you(),
                Types::LAND,
            ))),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
