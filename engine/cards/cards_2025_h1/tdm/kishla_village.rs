// Generated from the card store by `just card header`: notes go below the end marker.
//! Kishla Village
//! Land
//!
//! This land enters tapped unless you control an Island or a Swamp.
//! {T}: Add {G}.
//! {3}{G}, {T}: Surveil 2. (Look at the top two cards of your library, then put any number of them
//! into your graveyard and the rest on top of your library in any order.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KishlaVillage
    .abilities(&[
        Ability::replacing(&Replacement::enters_tapped_unless_you_control(
            1,
            &Filter::AnyOf(&[
                Filter::Subtype(Subtype::Island),
                Filter::Subtype(Subtype::Swamp),
            ]),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::activated(Cost::of(mana("{3}{G}"), &[CostPart::TAP])).effect(&surveil(you(), 2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
