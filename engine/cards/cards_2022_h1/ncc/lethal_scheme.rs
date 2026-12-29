// Generated from the card store by `just card header`: notes go below the end marker.
//! Lethal Scheme {2}{B}{B}
//! Instant
//!
//! Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell
//! pays for {1} or one mana of that creature's color.)
//! Destroy target creature or planeswalker. Each creature that convoked this spell connives. (Draw
//! a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on that
//! creature.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LethalScheme
    .keywords(Keywords::CONVOKE)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
        ))
        .effect(&sequence(&[
            destroy(target()),
            Effect::Keyword(&KeywordEffect::Connive {
                objects: Objects::Convoked,
                count: Amount::Fixed(1),
            }),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
