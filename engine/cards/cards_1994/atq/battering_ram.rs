// Generated from the card store by `just card header`: notes go below the end marker.
//! Battering Ram {2}
//! Artifact Creature — Construct, 1/1
//!
//! At the beginning of combat on your turn, this creature gains banding until end of combat. (Any
//! creatures with banding, and up to one without, can attack in a band. Bands are blocked as a
//! group. If any creatures with banding you control are being blocked by a creature, you divide
//! that creature's combat damage, not its controller, among any of the creatures it's blocking.)
//! Whenever this creature becomes blocked by a Wall, destroy that Wall at end of combat.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const WALL: Filter = Filter::Subtype(Subtype::Wall);

pub static CARD: CardDef = Printed::BatteringRam
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &modify(
                this(),
                &[Modification::AddKeywords(Keywords::BANDING)],
                Duration::EndOfCombat,
            ),
        ),
        Ability::triggered(&const { Trigger::becomes_blocked_by(&WALL) })
            .effect(&delay_with(2, Objects::TriggeredOn)),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&destroy(Objects::Carried)),
    ])
    .card();
