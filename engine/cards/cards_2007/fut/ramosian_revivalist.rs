// Generated from the card store by `just card header`: notes go below the end marker.
//! Ramosian Revivalist {3}{W}
//! Creature — Human Rebel Cleric, 2/2
//!
//! {6}, {T}: Return target Rebel permanent card with mana value 5 or less from your graveyard to
//! the battlefield.
// End of the generated card header.
// Provisional (unread a5255626dd2e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RamosianRevivalist
    .abilities(
        &[Ability::activated(Cost::of(mana("{6}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Subtype(Subtype::Rebel),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(5),
                ]),
            ))
            .effect(&return_to_battlefield(target()))],
    )
    .card();
