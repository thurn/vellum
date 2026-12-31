// Generated from the card store by `just card header`: notes go below the end marker.
//! Mishra's War Machine {7}
//! Artifact Creature — Juggernaut, 5/5
//!
//! Banding (Any creatures with banding, and up to one without, can attack in a band. Bands are
//! blocked as a group. If any creatures with banding you control are blocking or being blocked by a
//! creature, you divide that creature's combat damage, not its controller, among any of the
//! creatures it's being blocked by or is blocking.)
//! At the beginning of your upkeep, this creature deals 3 damage to you unless you discard a card.
//! If it deals damage to you this way, tap it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MishrasWarMachine
    .keywords(Keywords::BANDING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            unless(
                &deal_damage_to(you(), 3),
                you(),
                Cost::part(&CostPart::discard(Filter::Any)),
            ),
            if_then(
                Condition::IsPlayer(you(), Players::DamagedThisWay),
                &Effect::Tap(this()),
            ),
        ])),
    ])
    .card();
