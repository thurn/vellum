// Generated from the card store by `just card header`: notes go below the end marker.
//! Consumed by Greed {1}{B}{B}
//! Instant
//!
//! Gift a card (You may promise an opponent a gift as you cast this spell. If you do, they draw a
//! card before its other effects.)
//! Target opponent sacrifices a creature with the greatest power among creatures they control. If
//! the gift was promised, return target creature card from your graveyard to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::GIFT_A_CARD;

pub static CARD: CardDef = Printed::ConsumedByGreed
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::opponent(),
            TargetSpec::graveyard_card(Filter::All(&[creature(), yours()]))
                .if_paid(CastingKind::Gift),
        ])
        .effect(&sequence(&[
            Effect::gift_promised(&GIFT_A_CARD),
            sacrifice_chosen(
                target_player(),
                Filter::All(&[
                    creature(),
                    Filter::GreatestOfController(Stat::Power, Types::CREATURE),
                ]),
                1,
            ),
            if_then(
                Condition::Paid(CastingKind::Gift),
                &return_to_hand(nth_target(1)),
            ),
        ]))])
    .casting(&[CastingOption::Gift])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GREED: &str = Card::ConsumedByGreed;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Consumed by Greed with a gift takes one of the strongest creatures and returns a card",
    )
    // Dark Ritual keeps player 0 holding priority, so the turn does not move on.
    .interaction(&[Card::DarkRitual])
    .battlefield(P0, &[Card::Swamp; 4])
    .library(P0, &[Card::Swamp; 2])
    .library(P1, &[Card::Swamp; 2])
    .hand(P0, &[GREED, Card::DarkRitual])
    .graveyard(P0, &[Prop::Vanilla, Prop::ColorlessCreature])
    .battlefield(
        P1,
        &[Prop::GreenWhiteCreature, Prop::Flier, Prop::GreenCreature],
    )
    .actions(&[
        Action::Cast {
            player: P0,
            card: GREED,
            face: FaceIx::FRONT,
            costs: Castings::only(0),
        },
        ME.targets(Prop::Vanilla),
        Resolve,
        // Two creatures are tied at power 3, so their controller chooses between them.
        THEM.picks(Prop::Flier),
        THEM.has(Zone::Graveyard, Prop::Flier, 1),
        THEM.controls(Prop::GreenWhiteCreature, 1),
        THEM.controls(Prop::GreenCreature, 1),
        THEM.has_cards(Zone::Hand, 1),
        ME.has(Zone::Hand, Prop::Vanilla, 1),
    ])];
}
