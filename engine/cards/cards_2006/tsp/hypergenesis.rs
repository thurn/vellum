// Generated from the card store by `just card header`: notes go below the end marker.
//! Hypergenesis
//! Sorcery
//!
//! Suspend 3—{1}{G}{G}
//! Starting with you, each player may put an artifact, creature, enchantment, or land card from
//! their hand onto the battlefield. Repeat this process until no one puts a card onto the
//! battlefield.
// End of the generated card header.

use crate::prelude::*;

/// The cards enter one player at a time, unlike Show and Tell's: the next player sees what the
/// last one put onto the battlefield before choosing.
static EACH_PUTS_ONE: Effect = starting_with_you(
    each_player(),
    &sequence(&[
        may_choose_hidden(
            that_player(),
            cards_in(
                Zone::Hand,
                &that_player(),
                Filter::Types(
                    Types::ARTIFACT
                        .union(Types::CREATURE)
                        .union(Types::ENCHANTMENT)
                        .union(Types::LAND),
                ),
            ),
            Prompt::new(Purpose::Look)
                .most(1)
                .places(Place::Battlefield, Place::None),
        ),
        put_onto_battlefield(&onto_battlefield(those())),
    ]),
);

pub static CARD: CardDef = Printed::Hypergenesis
    .abilities(&[
        Ability::suspend(3, mana("{1}{G}{G}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
        Ability::spell().effect(&Effect::Repeat {
            player: Players::You,
            body: &EACH_PUTS_ONE,
            stop: Stop::Unless(&Condition::Did),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HYPER: &str = Card::Hypergenesis;
    const OUTBURST: &str = Card::ViolentOutburst;

    pub const SCENARIOS: &[Scenario] = &[
        // The second pass repeats although only the opponent put a card, and the third although
        // only the controller did. The instants drawn on the way can't be put anywhere.
        Scenario::new("Hypergenesis repeats while either player still puts a card")
            .hand(P0, &[HYPER, Prop::Vanilla, Prop::Flier])
            .hand(P1, &[Prop::Vanilla, Prop::Flier])
            .battlefield(P0, &[Card::Forest; 3])
            .library(P0, &[Prop::Instant; 6])
            .library(P1, &[Prop::Instant; 6])
            .actions(&[
                ME.activates(HYPER, 0),
                ME.has(Zone::Exile, HYPER, 1),
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                advance_to(5, TurnStep::Upkeep),
                Resolve,
                advance_to(7, TurnStep::Upkeep),
                Resolve,
                Resolve,
                ME.chooses(DecisionKind::CastOffer, HYPER),
                Resolve,
                ME.picks_up_to(Prop::Vanilla),
                THEM.picks_up_to(Prop::Vanilla),
                ME.done_picking(),
                THEM.picks_up_to(Prop::Flier),
                ME.picks_up_to(Prop::Flier),
                // The fourth pass asks both players again, and nobody puts a card.
                ME.controls(Prop::Vanilla, 1),
                ME.controls(Prop::Flier, 1),
                THEM.controls(Prop::Flier, 1),
                THEM.controls(Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, HYPER, 1),
                stack(0),
            ]),
        // "Starting with you" is the spell's controller, though it is the other player's turn.
        Scenario::new("Hypergenesis cast on an opponent's turn asks its controller first")
            .interaction(&[OUTBURST])
            .hand(P0, &[Prop::Vanilla])
            .hand(P1, &[OUTBURST, Prop::Flier])
            .battlefield(P1, &[Card::Forest, Card::Mountain, Card::Mountain])
            .library(P1, &[Card::Island, HYPER, Card::Island])
            .actions(&[
                THEM.casts(OUTBURST),
                Resolve,
                THEM.chooses(DecisionKind::CastOffer, HYPER),
                Resolve,
                THEM.picks_up_to(Prop::Flier),
                ME.picks_up_to(Prop::Vanilla),
                THEM.controls(Prop::Flier, 1),
                ME.controls(Prop::Vanilla, 1),
                THEM.has(Zone::Graveyard, HYPER, 1),
                stack(0),
            ]),
    ];
}
