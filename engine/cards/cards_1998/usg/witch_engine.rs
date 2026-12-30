// Generated from the card store by `just card header`: notes go below the end marker.
//! Witch Engine {5}{B}
//! Creature — Horror, 4/4
//!
//! Swampwalk (This creature can't be blocked as long as defending player controls a Swamp.)
//! {T}: Add {B}{B}{B}{B}. Target opponent gains control of this creature. (Activate only as an
//! instant.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitchEngine
    .keywords(Keywords::SWAMPWALK)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            add_mana_of_kind(you(), ManaColor::Black, Amount::Fixed(4)),
            modify(
                this(),
                &[Modification::ControlBy(&target_player())],
                Duration::Indefinite,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;


    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "the ability adds four black mana and gives Witch Engine to the targeted opponent",
    )
    .battlefield(P0, &[Card::WitchEngine])
    .actions(&[
        ME.activates(Card::WitchEngine, 0),
        ME.tapped(Card::WitchEngine, 1),
        ME.mana(ManaColor::Black, 0),
        stack(1),
        Resolve,
        ME.mana(ManaColor::Black, 4),
        ME.controls(Card::WitchEngine, 0),
        THEM.controls(Card::WitchEngine, 1),
    ])];
}
