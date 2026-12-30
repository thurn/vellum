// Generated from the card store by `just card header`: notes go below the end marker.
//! Clay Golem {4}
//! Artifact Creature — Golem, 4/4
//!
//! {6}, Roll a d8: Monstrosity X, where X is the result. (If this creature isn't monstrous, put X
//! +1/+1 counters on it and it becomes monstrous.)
//! Berserk — When this creature becomes monstrous, destroy target permanent.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClayGolem
    .abilities(&[
        Ability::activated(Cost::of(mana("{6}"), &[CostPart::RollDie(8)]))
            .effect(&Effect::Monstrosity(Amount::X)),
        Ability::triggered(&Trigger::BECOMES_MONSTROUS)
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&destroy(target())),
    ])
    .flavor_words(&[FlavorWord::new(1, "Berserk")])
    .card();
