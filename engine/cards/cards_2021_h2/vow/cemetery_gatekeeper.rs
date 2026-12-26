// Generated from the card store by `just card header`: notes go below the end marker.
//! Cemetery Gatekeeper {1}{R}
//! Creature — Vampire, 2/1
//!
//! First strike
//! When this creature enters, exile a card from a graveyard.
//! Whenever a player plays a land or casts a spell, if it shares a card type with the exiled card,
//! this creature deals 2 damage to that player.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Exile a card from a graveyard."
static EXILE_A_CARD: Effect = sequence(&[
    choose(
        you(),
        Objects::All {
            zone: Zone::Graveyard,
            filter: Filter::Any,
        },
        Prompt::new(Purpose::Choose).most(1),
    ),
    exile_linked(those()),
]);

/// "If it shares a card type with the exiled card".
static SHARES_A_CARD_TYPE: Condition = Condition::Is(
    Objects::TriggeredOn,
    Filter::SharesCardTypeWith(&Objects::ExiledWithThis),
);

pub static CARD: CardDef = Printed::CemeteryGatekeeper
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        when_enters(&EXILE_A_CARD),
        Ability::triggered(&Trigger::plays_from(Players::EachPlayer, ZoneSet::ALL))
            .only_if(&SHARES_A_CARD_TYPE)
            .effect(&deal_damage_to(that_player(), 2)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Cemetery Gatekeeper damages each player who casts the exiled card's type",
    )
    .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::Plains])
    .battlefield(P1, &[Card::Island, Card::Island])
    .hand(
        P0,
        &[Card::CemeteryGatekeeper, Card::Mountain, Prop::Sorcery],
    )
    .hand(P1, &[Prop::Instant])
    .graveyard(P1, &[Prop::Instant])
    .actions(&[
        ME.casts(Card::CemeteryGatekeeper),
        Resolve,
        Resolve,
        THEM.has(Zone::Exile, Prop::Instant, 1),
        // A land and a sorcery share no card type with an instant.
        ME.plays(Card::Mountain),
        stack(0),
        ME.casts(Prop::Sorcery),
        stack(1),
        THEM.casts(Prop::Instant),
        Resolve,
        THEM.life(18),
        ME.life(20),
    ])];
}
