// Generated from the card store by `just card header`: notes go below the end marker.
//! Braids's Frightful Return {2}{B}
//! Enchantment — Saga
//!
//! Read ahead (Choose a chapter and start with that many lore counters. Add one after your draw
//! step. Skipped chapters don't trigger. Sacrifice after III.)
//! I — You may sacrifice a creature. If you do, each opponent discards a card.
//! II — Return target creature card from your graveyard to your hand.
//! III — Target opponent may sacrifice a nonland, nontoken permanent of their choice. If they
//! don't, they lose 2 life and you draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

/// "Sacrifice a nonland, nontoken permanent of their choice."
const A_PERMANENT: Cost = Cost::of_parts(&[CostPart::Chosen(
    CostAction::Sacrifice,
    Chosen {
        zone: Zone::Battlefield,
        filter: Filter::All(&[nonland(), Filter::Not(&Filter::Token)]),
        other: false,
        measure: Measure::Count(1),
    },
)]);

pub static CARD: CardDef = Printed::BraidssFrightfulReturn
    .keywords(Keywords::READ_AHEAD)
    .abilities(&[
        Ability::chapter(1).effect(&sequence(&[
            may(
                you(),
                &sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1),
            ),
            if_then(Condition::Did, &discard(each_opponent(), 1)),
        ])),
        Ability::chapter(2)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
        Ability::chapter(3)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                may_pay_cost(target_player(), A_PERMANENT),
                if_then(
                    Condition::Not(&Condition::Did),
                    &sequence(&[lose_life(target_player(), 2), draw(you(), 1)]),
                ),
            ])),
    ])
    .card();
