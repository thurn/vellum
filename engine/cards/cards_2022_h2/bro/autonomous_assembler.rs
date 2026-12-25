// Generated from the card store by `just card header`: notes go below the end marker.
//! Autonomous Assembler {5}
//! Artifact Creature — Assembly-Worker, 4/5
//!
//! Prototype {1}{W} — 2/2 (You may cast this spell with different mana cost, color, and size. It
//! keeps its abilities and types.)
//! Vigilance
//! {1}, {T}: Put a +1/+1 counter on target Assembly-Worker you control.
// End of the generated card header.
// Provisional (unread ad673afd735c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static ABILITIES: &[Ability] = &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[
            Filter::Subtype(Subtype::AssemblyWorker),
            Filter::Whose(&Players::You),
        ]),
    ))
    .effect(&add_counters(target(), CounterKind::PlusOne, 1))];
const FACE: Face = Printed::AutonomousAssembler
    .keywords(Keywords::VIGILANCE)
    .abilities(ABILITIES);

pub static CARD: CardDef = card(Card::AutonomousAssembler, &[FACE, FACE.prototyped()]);
