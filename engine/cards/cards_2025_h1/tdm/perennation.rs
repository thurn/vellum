// Generated from the card store by `just card header`: notes go below the end marker.
//! Perennation {3}{W}{B}{G}
//! Sorcery
//!
//! Return target permanent card from your graveyard to the battlefield with a hexproof counter and
//! an indestructible counter on it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Permanent card from your graveyard".
const YOUR_PERMANENT_CARD: Filter = Filter::All(&[
    Filter::Types(Types::PERMANENT),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::Perennation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::graveyard_card(YOUR_PERMANENT_CARD))
        .effect(&put_onto_battlefield(&PutOnto {
            objects: target(),
            under: None,
            tapped: false,
            linked: false,
            attacking: None,
            counters: &[
                (CounterKind::Hexproof, Amount::Fixed(1)),
                (CounterKind::Indestructible, Amount::Fixed(1)),
            ],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        }))])
    .card();
