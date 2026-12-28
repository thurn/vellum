// Generated from the card store by `just card header`: notes go below the end marker.
//! Pure Intentions {W}
//! Instant — Arcane
//!
//! Whenever a spell or ability an opponent controls causes you to discard cards this turn, return
//! those cards from your graveyard to your hand.
//! When a spell or ability an opponent controls causes you to discard this card, return this card
//! from your graveyard to your hand at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PureIntentions
    .abilities(&[
        Ability::spell().effect(&grant_trigger(1)),
        Ability::triggered(
            &Trigger::of(
                vellum_card::TriggerEvent::DiscardedByOpponent,
                vellum_card::Subject::A(Filter::Any),
            )
            .whose(Players::You)
            .batched()
            .until(Duration::EndOfTurn),
        )
        .effect(&return_to_hand(matching(
            &Objects::TriggeredOn,
            Filter::InZone(Zone::Graveyard),
        ))),
        Ability::triggered(&Trigger::DISCARDED_BY_OPPONENT)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .effect(&delay(3)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_hand(Objects::ThisIn(Zone::Graveyard))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// On P1's turn, P0 holds Pure Intentions and two creature cards, and P1 can cast Mind Rot.
    const fn mind_rot(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, &[Card::Plains, Card::Island])
            .battlefield(P1, &[Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P1, &[Card::MindRot])
            .at(2, P1, TurnStep::PrecombatMain)
    }

    pub const SCENARIOS: &[Scenario] = &[
        // Mind Rot's two discards are one event for the ability (see CR 603.2c), so a single
        // ability returns both cards.
        mind_rot("one ability returns both cards that one spell has you discard")
            .interaction(&[Card::MindRot])
            .hand(P0, &[Card::PureIntentions, Prop::Vanilla, Prop::Flier])
            .actions(&[
                THEM.casts(Card::MindRot),
                THEM.targets_player(ME),
                ME.casts(Card::PureIntentions),
                Resolve,
                Resolve,
                ME.picks(Prop::Vanilla),
                ME.has_cards(Zone::Hand, 0),
                stack(1),
                Resolve,
                ME.has(Zone::Hand, Prop::Vanilla, 1),
                ME.has(Zone::Hand, Prop::Flier, 1),
                ME.has(Zone::Graveyard, Card::PureIntentions, 1),
            ]),
        mind_rot("countering the ability keeps both cards in the graveyard")
            .interaction(&[Card::MindRot, Card::Stifle])
            .hand(P0, &[Card::PureIntentions, Prop::Vanilla, Prop::Flier])
            .battlefield(P1, &[Card::Swamp, Card::Swamp, Card::Swamp, Card::Island])
            .hand(P1, &[Card::MindRot, Card::Stifle])
            .actions(&[
                THEM.casts(Card::MindRot),
                THEM.targets_player(ME),
                ME.casts(Card::PureIntentions),
                Resolve,
                Resolve,
                ME.picks(Prop::Vanilla),
                stack(1),
                THEM.casts(Card::Stifle),
                Resolve,
                stack(0),
                ME.has_cards(Zone::Hand, 0),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, Prop::Flier, 1),
            ]),
        Scenario::new("cards your own spell has you discard stay in the graveyard")
            .interaction(&[Card::MindRot])
            .battlefield(P0, &[Card::Plains, Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(
                P0,
                &[
                    Card::PureIntentions,
                    Card::MindRot,
                    Prop::Vanilla,
                    Prop::Flier,
                ],
            )
            .actions(&[
                ME.casts(Card::PureIntentions),
                Resolve,
                ME.casts(Card::MindRot),
                ME.targets_player(ME),
                Resolve,
                ME.picks(Prop::Vanilla),
                stack(0),
                ME.has_cards(Zone::Hand, 0),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, Prop::Flier, 1),
            ]),
    ];
}
