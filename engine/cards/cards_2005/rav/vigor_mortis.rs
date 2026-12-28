// Generated from the card store by `just card header`: notes go below the end marker.
//! Vigor Mortis {2}{B}{B}
//! Sorcery
//!
//! Return target creature card from your graveyard to the battlefield. If {G} was spent to cast
//! this spell, that creature enters with an additional +1/+1 counter on it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VigorMortis
    .abilities(&[Ability::spell()
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            creature(),
            yours(),
        ])))
        .effect(&if_else(
            Condition::SpentMana(mana("{G}")),
            &put_onto_battlefield(&PutOnto {
                objects: target(),
                under: Some(Players::You),
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[(CounterKind::PlusOne, Amount::Fixed(1))],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
            &return_to_battlefield(target()),
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
