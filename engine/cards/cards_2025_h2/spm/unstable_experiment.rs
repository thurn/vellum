// Generated from the card store by `just card header`: notes go below the end marker.
//! Unstable Experiment {1}{U}
//! Instant
//!
//! Target player draws a card, then up to one target creature you control connives. (Draw a card,
//! then discard a card. If you discarded a nonland card, put a +1/+1 counter on that creature.)
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnstableExperiment
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::player(),
            TargetSpec::up_to_one(TargetKind::Permanent, creature_you_control()),
        ])
        .effect(&sequence(&[
            draw(target_player(), 1),
            Effect::Keyword(&KeywordEffect::Connive {
                objects: nth_target(1),
                count: Amount::Fixed(1),
            }),
        ]))])
    .card();
