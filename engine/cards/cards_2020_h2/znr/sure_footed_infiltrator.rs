// Generated from the card store by `just card header`: notes go below the end marker.
//! Sure-Footed Infiltrator {3}{U}
//! Creature — Merfolk Rogue, 2/3
//!
//! Tap another untapped Rogue you control: This creature can't be blocked this turn.
//! Whenever this creature deals combat damage to a player, draw a card.
// End of the generated card header.
// Provisional (unread a2f8b21c2439, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::SureFootedInfiltrator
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
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(this()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 1)),
    ])
    .card();
