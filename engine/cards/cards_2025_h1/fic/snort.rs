// Generated from the card store by `just card header`: notes go below the end marker.
//! Snort {3}{R}
//! Sorcery
//!
//! Each player may discard their hand and draw five cards. Then Snort deals 5 damage to each
//! opponent who discarded their hand this way.
//! Flashback {5}{R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PLAYERS_WHO_DISCARDED: Players = Players::EachOther(&Players::Unpaid);
const OPPONENTS_WHO_DISCARDED: Players = Players::Who(
    &Players::EachOpponent,
    &Condition::Not(&Condition::IsPlayer(Players::You, Players::Unpaid)),
);

pub static CARD: CardDef = Printed::Snort
    .abilities(&[Ability::spell().effect(&each_may_pay(
        Players::EachPlayer,
        Cost::part(&CostPart::DiscardHand),
        &sequence(&[
            draw(PLAYERS_WHO_DISCARDED, 5),
            Effect::DealDamage {
                to: Recipients::Players(OPPONENTS_WHO_DISCARDED),
                amount: Amount::Fixed(5),
            },
        ]),
    ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{5}{R}"),
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("damages empty-hand acceptor and skips decliner")
                .seats(3)
                .battlefield(P0, &[Card::Mountain; 4])
                .hand(P0, &[Card::Snort, Card::Island])
                .hand(P1, &[])
                .hand(P2, &[Card::Plains])
                .library(P0, &[Card::Swamp; 6])
                .library(P1, &[Card::Forest; 6])
                .library(P2, &[Card::Mountain; 6])
                .actions(&[
                    ME.casts(Card::Snort),
                    Resolve,
                    ME.yes(),
                    THEM.yes(),
                    Player(P2).no(),
                    ME.has_cards(Zone::Hand, 5),
                    ME.life(20),
                    THEM.has_cards(Zone::Hand, 5),
                    THEM.life(15),
                    Player(P2).has_cards(Zone::Hand, 1),
                    Player(P2).life(20),
                ]),
        ];
}
