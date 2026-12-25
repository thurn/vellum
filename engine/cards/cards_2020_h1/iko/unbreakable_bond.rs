// Generated from the card store by `just card header`: notes go below the end marker.
//! Unbreakable Bond {4}{B}
//! Sorcery
//!
//! Return target creature card from your graveyard to the battlefield with a lifelink counter on
//! it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::UnbreakableBond
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&put_onto_battlefield(&PutOnto {
            objects: target(),
            under: None,
            tapped: false,
            linked: false,
            attacking: None,
            counters: &[(CounterKind::Lifelink, Amount::Fixed(1))],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        }))])
    .card();
