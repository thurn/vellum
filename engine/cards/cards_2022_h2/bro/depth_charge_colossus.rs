// Generated from the card store by `just card header`: notes go below the end marker.
//! Depth Charge Colossus {9}
//! Artifact Creature — Dreadnought, 9/9
//!
//! Prototype {4}{U}{U} — 6/6 (You may cast this spell with different mana cost, color, and size. It
//! keeps its abilities and types.)
//! This creature doesn't untap during your untap step.
//! {3}: Untap this creature.
// End of the generated card header.
// Provisional (unread a4e4b064716a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static ABILITIES: &[Ability] = &[
    Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::UntapInUntapStep(Objects::This),
        when: When::Never,
    }),
    Ability::activated(Cost::mana(mana("{3}"))).effect(&Effect::Untap(this())),
];
const FACE: Face = Printed::DepthChargeColossus.abilities(ABILITIES);

pub static CARD: CardDef = card(Card::DepthChargeColossus, &[FACE, FACE.prototyped()]);
