// Generated from the card store by `just card header`: notes go below the end marker.
//! Colossal Rattlewurm {2}{G}{G}
//! Creature — Wurm, 6/5
//!
//! Colossal Rattlewurm has flash as long as you control a Desert.
//! Trample
//! {1}{G}, Exile this card from your graveyard: Search your library for a Desert card, put it onto
//! the battlefield tapped, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static A_DESERT: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Desert),
        yours(),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::ColossalRattlewurm
    .flash_if(&A_DESERT)
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{G}"),
        &[CostPart::This(CostAction::Exile)],
    ))
    .in_graveyard()
    .effect(&search(
        you(),
        Filter::Subtype(Subtype::Desert),
        Found::OntoBattlefieldTapped,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
