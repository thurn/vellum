// Generated from the card store by `just card header`: notes go below the end marker.
//! Gond Gate
//! Land — Gate
//!
//! Gates you control enter untapped.
//! {T}: Add {C}.
//! {T}: Add one mana of any color that a Gate you control could produce.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GATE_YOU_CONTROL: Filter = Filter::All(&[Filter::Subtype(Subtype::Gate), yours()]);

pub static CARD: CardDef = Printed::GondGate
    .abilities(&[
        Ability::replacing(&Replacement::enter_untapped(&GATE_YOU_CONTROL)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_of(Cost::TAP, &[Term::colors_could_produce(&GATE_YOU_CONTROL)]),
    ])
    .card();
