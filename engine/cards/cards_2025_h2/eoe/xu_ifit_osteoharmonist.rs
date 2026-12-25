// Generated from the card store by `just card header`: notes go below the end marker.
//! Xu-Ifit, Osteoharmonist {1}{B}{B}
//! Legendary Creature — Human Wizard, 2/3
//!
//! {T}: Return target creature card from your graveyard to the battlefield. It's a Skeleton in
//! addition to its other types and has no abilities. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static RAISE: PutOnto = PutOnto {
    objects: target(),
    under: None,
    tapped: false,
    linked: false,
    attacking: None,
    counters: &[],
    changed: &[
        Modification::AddSubtypeWord(vellum_card::SubtypeWord::new(Subtype::Skeleton)),
        Modification::LoseAllAbilities,
    ],
    attacking_if: None,
    counters_if: None,
};

pub static CARD: CardDef = Printed::XuIfitOsteoharmonist
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            creature(),
            yours(),
        ])))
        .effect(&put_onto_battlefield(&RAISE))
        .as_a_sorcery()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
