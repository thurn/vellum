// Generated from the card store by `just card header`: notes go below the end marker.
//! Auriok Salvagers {3}{W}
//! Creature — Human Soldier, 2/4
//!
//! {1}{W}: Return target artifact card with mana value 1 or less from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread fbaf35824469, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AuriokSalvagers
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{W}")))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
                mana_value_at_most(1),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
