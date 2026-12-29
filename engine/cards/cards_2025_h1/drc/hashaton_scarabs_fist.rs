// Generated from the card store by `just card header`: notes go below the end marker.
//! Hashaton, Scarab's Fist {W}{B}
//! Legendary Creature — Zombie Wizard, 1/3
//!
//! Whenever you discard a creature card, you may pay {2}{U}. If you do, create a tapped token
//! that's a copy of that card, except it's a 4/4 black Zombie.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HashatonScarabsFist
    .abilities(&[Ability::triggered(
        &Trigger::of(TriggerEvent::Discards, vellum_card::Subject::A(creature()))
            .whose(Players::You),
    )
    .effect(&sequence(&[
        may_pay(you(), mana("{2}{U}")),
        if_then(
            if_you_do(),
            &create_copies_arriving(
                you(),
                Objects::TriggeredOn,
                Amount::Fixed(1),
                Some(ExceptIx::new(0)),
                &Arrival::TAPPED,
            ),
        ),
    ]))])
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(4, 4),
        CopyChange::Colors(vellum_card::ColorWords::new(Colors::BLACK)),
        CopyChange::CreatureType(Subtype::Zombie),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
