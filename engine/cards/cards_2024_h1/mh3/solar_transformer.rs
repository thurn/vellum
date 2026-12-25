// Generated from the card store by `just card header`: notes go below the end marker.
//! Solar Transformer {2}
//! Artifact
//!
//! This artifact enters tapped.
//! When this artifact enters, you get {E}{E}{E} (three energy counters).
//! {T}: Add {C}.
//! {T}, Pay {E}: Add one mana of any color.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SolarTransformer
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        when_enters(&add_player_counters(you(), CounterKind::Energy, 3)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::PayCounters(CounterKind::Energy, 1)]),
            ManaSet::any_color(1),
        ),
    ])
    .card();
