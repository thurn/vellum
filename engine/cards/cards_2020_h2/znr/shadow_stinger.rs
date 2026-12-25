// Generated from the card store by `just card header`: notes go below the end marker.
//! Shadow Stinger {2}{B}
//! Creature — Vampire Rogue, 1/4
//!
//! Tap another untapped Rogue you control: This creature gains deathtouch until end of turn.
//! Whenever this creature deals combat damage to a player, that player mills three cards. (They put
//! the top three cards of their library into their graveyard.)
// End of the generated card header.
// Provisional (unread 134ce2fa83f3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::ShadowStinger
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Rogue),
                    Filter::Whose(&Players::You),
                ]),
                other: true,
                measure: Measure::Count(1),
            },
        )]))
        .effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&mill(that_player(), 3)),
    ])
    .card();
