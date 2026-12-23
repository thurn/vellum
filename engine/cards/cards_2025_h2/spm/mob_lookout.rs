// Generated from the card store by `just card header`: notes go below the end marker.
//! Mob Lookout {1}{U/B}
//! Creature — Human Rogue Villain, 0/3
//!
//! When this creature enters, target creature you control connives. (Draw a card, then discard a
//! card. If you discarded a nonland card, put a +1/+1 counter on that creature.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MobLookout
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&Effect::Keyword(&KeywordEffect::Connive {
            objects: target(),
            count: Amount::Fixed(1),
        }))])
    .card();
