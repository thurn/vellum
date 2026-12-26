// Generated from the card store by `just card header`: notes go below the end marker.
//! Diregraf Scavenger {3}{B}
//! Creature — Zombie Bear, 2/3
//!
//! Deathtouch (Any amount of damage this deals to a creature is enough to destroy it.)
//! When this creature enters, exile up to one target card from a graveyard. If a creature card was
//! exiled this way, each opponent loses 2 life and you gain 2 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiregrafScavenger
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(
            TargetKind::GraveyardCard,
            Filter::Any,
        ))
        .effect(&sequence(&[
            exile(target()),
            if_then(
                exists(&Objects::Matching(&Objects::Those, creature())),
                &sequence(&[lose_life(each_opponent(), 2), gain_life(you(), 2)]),
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
