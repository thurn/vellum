// Generated from the card store by `just card header`: notes go below the end marker.
//! Mechanical Mobster {3}
//! Artifact Creature — Human Robot Villain, 2/1
//!
//! When this creature enters, exile up to one target card from a graveyard. Target creature you
//! control connives. (Draw a card, then discard a card. If you discarded a nonland card, put a
//! +1/+1 counter on that creature.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::KeywordEffect;

/// "Target creature you control connives" (CR 701.50a): the creature that connives is not this one.
static CONNIVE_TARGET: KeywordEffect = KeywordEffect::Connive {
    objects: nth_target(1),
    count: Amount::Fixed(1),
};

pub static CARD: CardDef = Printed::MechanicalMobster
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .targeting(&[
            TargetSpec::up_to_one(TargetKind::GraveyardCard, Filter::Any),
            TargetSpec::permanent(creature_you_control()),
        ])
        .effect(&sequence(&[
            exile(nth_target(0)),
            Effect::Keyword(&CONNIVE_TARGET),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
