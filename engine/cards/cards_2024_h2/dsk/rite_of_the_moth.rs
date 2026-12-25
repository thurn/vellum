// Generated from the card store by `just card header`: notes go below the end marker.
//! Rite of the Moth {1}{W}{B}{B}
//! Sorcery
//!
//! Return target creature card from your graveyard to the battlefield with a finality counter on
//! it. (If a creature with a finality counter on it would die, exile it instead.)
//! Flashback {3}{W}{W}{B} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiteOfTheMoth
    .abilities(&[Ability::spell()
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            creature(),
            yours(),
        ])))
        .effect(&put_onto_battlefield(&PutOnto {
            objects: target(),
            under: Some(Players::You),
            tapped: false,
            linked: false,
            attacking: None,
            counters: &[(CounterKind::Finality, Amount::Fixed(1))],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        }))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{W}{W}{B}"),
        parts: &[],
    }])
    .card();
