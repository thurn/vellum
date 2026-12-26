// Generated from the card store by `just card header`: notes go below the end marker.
//! Generous Revival {2}{W}
//! Sorcery
//!
//! Return target creature card with mana value 3 or less from your graveyard to the battlefield
//! with an additional +1/+1 counter on it.
//! Flashback {4}{W} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread eb9dbd7a1497, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::GenerousRevival
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                mana_value_at_most(3),
            ]),
        ))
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
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .casting(&[CastingOption::Flashback {
        cost: mana("{4}{W}"),
        parts: &[],
    }])
    .card();
