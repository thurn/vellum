// Generated from the card store by `just card header`: notes go below the end marker.
//! Relentless X-ATM092 {6}
//! Artifact Creature — Robot Spider, 6/5
//!
//! This creature can't be blocked except by three or more creatures.
//! {8}: Return this card from your graveyard to the battlefield tapped with a finality counter on
//! it. (If a creature with a finality counter on it would die, exile it instead.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RelentlessXAtm092
    .abilities(&[
        Ability::rule_change(&blocked_by(Objects::This, BlockedBy::AtLeast(3))),
        Ability::activated(Cost::mana(mana("{8}")))
            .in_graveyard()
            .effect(&put_onto_battlefield(&PutOnto {
                objects: this(),
                under: None,
                tapped: true,
                linked: false,
                attacking: None,
                counters: &[(CounterKind::Finality, Amount::Fixed(1))],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            })),
    ])
    .card();
