// Generated from the card store by `just card header`: notes go below the end marker.
//! Camel {W}
//! Creature — Camel, 0/1
//!
//! Banding (Any creatures with banding, and up to one without, can attack in a band. Bands are
//! blocked as a group. If any creatures with banding you control are blocking or being blocked by a
//! creature, you divide that creature's combat damage, not its controller, among any of the
//! creatures it's being blocked by or is blocking.)
//! As long as this creature is attacking, prevent all damage Deserts would deal to this creature
//! and to creatures banded with this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FROM_DESERTS: DamageMatch = DamageMatch {
    source: Filter::Subtype(Subtype::Desert),
    to: Some(Recipients::Permanents(permanents(Filter::BandedWithThis))),
    combat: None,
};

pub static CARD: CardDef = Printed::Camel
    .keywords(Keywords::BANDING)
    .abilities(&[
        Ability::replacing(&Replacement::prevents_damage_matching(&FROM_DESERTS))
            .only_if(&Condition::Is(Objects::This, Filter::Attacking)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
