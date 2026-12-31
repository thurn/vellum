// Generated from the card store by `just card header`: notes go below the end marker.
//! Zareth San, the Trickster {3}{U}{B}
//! Legendary Creature — Merfolk Rogue, 4/4
//!
//! Flash
//! {2}{U}{B}, Return an unblocked attacking Rogue you control to its owner's hand: Put this card
//! from your hand onto the battlefield tapped and attacking.
//! Whenever Zareth San deals combat damage to a player, you may put target permanent card from that
//! player's graveyard onto the battlefield under your control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Defenders, PutOnto};

/// "An unblocked attacking Rogue you control".
const UNBLOCKED_ROGUE: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Rogue),
    Filter::Unblocked,
    Filter::Attacking,
    Filter::Whose(&Players::You),
]);

/// "Put this card from your hand onto the battlefield tapped and attacking": any defending
/// player or planeswalker, since this is not ninjutsu.
const ENTERS_ATTACKING: PutOnto = PutOnto {
    objects: Objects::This,
    under: None,
    tapped: true,
    linked: false,
    attacking: Some(Attacking::Players(Defenders::EachOpponent)),
    counters: &[],
    changed: &[],
    attacking_if: None,
    counters_if: None,
};

pub static CARD: CardDef = Printed::ZarethSanTheTrickster
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{2}{U}{B}"),
            &[CostPart::return_to_hand(UNBLOCKED_ROGUE)],
        ))
        .in_zones(ZoneSet::of(Zone::Hand))
        .effect(&put_onto_battlefield(&ENTERS_ATTACKING)),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(
                &TargetSpec::one(TargetKind::GraveyardCard, Filter::Types(Types::PERMANENT))
                    .that_player_controls(),
            )
            .effect(&may(
                you(),
                &put_onto_battlefield(&PutOnto {
                    objects: target(),
                    under: Some(you()),
                    tapped: false,
                    linked: false,
                    attacking: None,
                    counters: &[],
                    changed: &[],
                    attacking_if: None,
                    counters_if: None,
                }),
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Zareth San swaps in attacking for an unblocked Merfolk Windrobber")
                .interaction(&[Card::MerfolkWindrobber, Card::UndergroundSea])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(
                    P0,
                    &[
                        Card::UndergroundSea,
                        Card::UndergroundSea,
                        Card::UndergroundSea,
                        Card::UndergroundSea,
                        Card::MerfolkWindrobber,
                    ],
                )
                .hand(P0, &[Card::ZarethSanTheTrickster])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::choose(P0, DecisionKind::Attacker, Card::MerfolkWindrobber),
                    Action::activate(P0, Card::ZarethSanTheTrickster, 0),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Hand,
                        card: Some(Card::MerfolkWindrobber),
                        count: 1,
                    }),
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: Card::ZarethSanTheTrickster,
                        count: 1,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 16,
                    }),
                ]),
        ];
}
