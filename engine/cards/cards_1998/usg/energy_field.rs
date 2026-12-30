// Generated from the card store by `just card header`: notes go below the end marker.
//! Energy Field {1}{U}
//! Enchantment
//!
//! Prevent all damage that would be dealt to you by sources you don't control.
//! When a card is put into your graveyard from anywhere, sacrifice this enchantment.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

static FROM_OTHERS: DamageMatch = DamageMatch {
    source: Filter::Not(&Filter::Whose(&Players::You)),
    to: Some(Recipients::Players(Players::You)),
    combat: None,
};

pub static CARD: CardDef = Printed::EnergyField
    .abilities(&[
        Ability::replacing(&Replacement::prevents_damage_matching(&FROM_OTHERS)),
        Ability::triggered(
            &const {
                Trigger::of(
                    TriggerEvent::PutIntoGraveyard { from: None },
                    Subject::A(Filter::Any),
                )
                .whose(Players::You)
            },
        )
        .effect(&sacrifice(this())),
    ])
    .card();
