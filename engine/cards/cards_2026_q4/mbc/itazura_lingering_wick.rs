// Generated from the card store by `just card header`: notes go below the end marker.
//! Itazura, Lingering Wick {2}{U}{R}
//! Legendary Creature — Spirit, 1/5
//!
//! At the beginning of your upkeep, exile the top three cards of your library. Each opponent
//! secretly chooses a number 0 or greater. Then those numbers are revealed. Choose an opponent with
//! the highest number. Itazura deals that much damage to them, then they may cast a spell from
//! among those cards without paying its mana cost. You put a card from among them that wasn't cast
//! this way into your hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ItazuraLingeringWick
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            exile(top_of_library(&you(), 3)),
            Effect::Choice(ChoiceEffect::OpponentsBidForExiled { among: those() }),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ITAZURA: &str = Card::ItazuraLingeringWick;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("highest bidder takes damage, casts free, controller takes uncast")
            .seats(3)
            .at(3, P2, TurnStep::End)
            .battlefield(P0, &[ITAZURA])
            .library(P0, &[Card::Mountain, Card::Island, Prop::Vanilla])
            .actions(&[
                // Advance to P0's upkeep where Itazura triggers.
                advance_to(4, TurnStep::Upkeep),
                Resolve,
                // P1 secretly bids 2, P2 secretly bids 5.
                Player(P1).chooses_number(2),
                Player(P2).chooses_number(5),
                // P2 takes 5 damage, casts Vanilla for free, and P0 puts Mountain in hand.
                Player(P2).chooses(DecisionKind::CastOffer, Prop::Vanilla),
                ME.chooses(DecisionKind::ChooseObject, Card::Mountain),
                // Vanilla resolves onto P2's battlefield.
                Resolve,
                Player(P2).life(15),
                Player(P1).life(20),
                Player(P2).controls(Prop::Vanilla, 1),
                ME.has(Zone::Hand, Card::Mountain, 1),
                ME.has_cards(Zone::Exile, 1),
            ]),
        Scenario::new("tied highest bidders let controller choose who takes damage")
            .seats(3)
            .at(3, P2, TurnStep::End)
            .battlefield(P0, &[ITAZURA])
            .library(
                P0,
                &[Card::Mountain, Card::Island, Prop::Vanilla, Card::Plains],
            )
            .actions(&[
                advance_to(4, TurnStep::Upkeep),
                Resolve,
                // P1 and P2 both secretly bid 3.
                Player(P1).chooses_number(3),
                Player(P2).chooses_number(3),
                // Controller breaks the tie by choosing P1.
                ME.chooses_player(Player(P1)),
                // P1 declines to cast Vanilla.
                Player(P1).answers(DecisionKind::CastOffer, Pick::Pass),
                // Controller puts Vanilla into hand.
                ME.chooses(DecisionKind::ChooseObject, Prop::Vanilla),
                Player(P1).life(17),
                Player(P2).life(20),
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                ME.has_cards(Zone::Exile, 2),
            ]),
    ];
}
