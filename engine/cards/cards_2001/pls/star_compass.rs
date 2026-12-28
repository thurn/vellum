// Generated from the card store by `just card header`: notes go below the end marker.
//! Star Compass {2}
//! Artifact
//!
//! This artifact enters tapped.
//! {T}: Add one mana of any color that a basic land you control could produce.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BASIC: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Supertypes(Supertypes::BASIC),
    Filter::Whose(&Players::You),
]);
static TERMS: [Term; 1] = [Term::colors_could_produce(&BASIC)];
pub static CARD: CardDef = Printed::StarCompass
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::mana_of(Cost::TAP, &TERMS),
    ])
    .card();
