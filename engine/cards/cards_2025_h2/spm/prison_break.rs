// Generated from the card store by `just card header`: notes go below the end marker.
//! Prison Break {4}{B}
//! Sorcery
//!
//! Return target creature card from your graveyard to the battlefield with an additional +1/+1
//! counter on it.
//! Mayhem {3}{B} (You may cast this card from your graveyard for {3}{B} if you discarded it this
//! turn. Timing rules still apply.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrisonBreak
    .abilities(&[Ability::spell()
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            creature(),
            yours(),
        ])))
        .effect(&put_onto_battlefield(&PutOnto {
            objects: target(),
            under: None,
            tapped: false,
            linked: false,
            attacking: None,
            counters: &[(CounterKind::PlusOne, Amount::Fixed(1))],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        }))])
    .casting(&[CastingOption::keyed(CostKeyword::Mayhem, mana("{3}{B}"))])
    .card();
