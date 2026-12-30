// Generated from the card store by `just card header`: notes go below the end marker.
//! Ertai's Meddling {X}{U}
//! Instant
//!
//! X can't be 0.
//! Target spell's controller exiles it with X delay counters on it.
//! At the beginning of each of that player's upkeeps, if that card is exiled, remove a delay
//! counter from it. If the card has no delay counters on it, the player puts it onto the stack as a
//! copy of the original spell.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "At the beginning of each of that player's upkeeps, if that card is exiled": the player is the
/// one who controlled the spell, whoever owns the card.
static EACH_OF_THEIR_UPKEEPS: Trigger =
    Trigger::step(TurnStep::Upkeep, Players::ThatPlayer).until(Duration::WhileAnyCarriedExiled);

/// "If the card has no delay counters on it".
const NONE_LEFT: Condition = Condition::Compare(
    Amount::Counters(Objects::Carried, CounterKind::Delay),
    Comparison::Equal,
    Amount::Fixed(0),
);

pub static CARD: CardDef = Printed::ErtaisMeddling
    .abilities(&[
        Ability::spell()
            .x_not_zero()
            .target(&TargetSpec::spell())
            .effect(&sequence(&[
                Effect::OnStack(StackEffect::ExileRemembered {
                    spell: target(),
                    kind: CounterKind::Delay,
                    count: &Amount::X,
                }),
                delay_with_player(1, Objects::ExiledThisWay, controller_of(target())),
            ])),
        Ability::triggered(&EACH_OF_THEIR_UPKEEPS).effect(&sequence(&[
            remove_counters(carried_object(), CounterKind::Delay, 1),
            if_then(
                NONE_LEFT,
                &Effect::OnStack(StackEffect::PutRemembered {
                    card: carried_object(),
                    player: that_player(),
                }),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MEDDLING: &str = Card::ErtaisMeddling;
    const BOLT: &str = Card::LightningBolt;
    const ISLAND: &str = Card::Island;
    const MOUNTAIN: &str = Card::Mountain;
    const BEARS: &str = Prop::GreenCreature;

    /// The opponent's turn, with cards to draw for the turns that follow.
    const TABLE: Scenario = Scenario::setup()
        .at(2, P1, TurnStep::PrecombatMain)
        .library(P0, &[ISLAND; 6])
        .library(P1, &[MOUNTAIN; 6]);

    /// The opponent's upkeep after `turn`, with the ability that removes a counter resolved.
    const fn upkeep(turn: u16) -> Action {
        advance_to(turn, TurnStep::Upkeep)
    }

    pub const SCENARIOS: &[Scenario] = &[
        TABLE
            .titled("a delayed Lightning Bolt hits its target at its controller's next upkeep")
            .interaction(&[BOLT])
            .hand(P0, &[MEDDLING])
            .battlefield(P0, &[ISLAND, ISLAND])
            .hand(P1, &[BOLT])
            .battlefield(P1, &[MOUNTAIN])
            .actions(&[
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                ME.casts(MEDDLING),
                THEM.has(Zone::Exile, BOLT, 1),
                ME.life(20),
                stack(0),
                advance_to(3, TurnStep::PrecombatMain),
                THEM.has(Zone::Exile, BOLT, 1),
                upkeep(4),
                stack(1),
                Resolve,
                stack(1),
                THEM.has(Zone::Exile, BOLT, 0),
                ME.life(20),
                Resolve,
                ME.life(17),
                THEM.has(Zone::Graveyard, BOLT, 1),
            ]),
        TABLE
            .titled("two delay counters take two of the controller's upkeeps")
            .hand(P0, &[MEDDLING])
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
            .hand(P1, &[BEARS])
            .battlefield(P1, &[Card::Forest, Card::Forest])
            .actions(&[
                THEM.casts(BEARS),
                ME.casts(MEDDLING),
                ME.x(2),
                upkeep(4),
                Resolve,
                THEM.has(Zone::Exile, BEARS, 1),
                stack(0),
                upkeep(6),
                Resolve,
                stack(1),
                Resolve,
                THEM.controls(BEARS, 1),
            ]),
        // CR 707.10: the copy has the value of X and the modes chosen for the original.
        TABLE
            .titled("a delayed Blaze keeps its X")
            .interaction(&[Card::Blaze])
            .hand(P0, &[MEDDLING])
            .battlefield(P0, &[ISLAND, ISLAND])
            .hand(P1, &[Card::Blaze])
            .battlefield(P1, &[MOUNTAIN; 5])
            .actions(&[
                THEM.casts(Card::Blaze),
                THEM.x(4),
                THEM.targets_player(ME),
                ME.casts(MEDDLING),
                upkeep(4),
                Resolve,
                Resolve,
                ME.life(16),
            ]),
        TABLE
            .titled("a delayed Izzet Charm keeps its mode and does nothing to a target that left")
            .interaction(&[Card::IzzetCharm, BOLT])
            .hand(P0, &[MEDDLING, BOLT])
            .battlefield(P0, &[ISLAND, ISLAND, MOUNTAIN, BEARS, Prop::Flier])
            .hand(P1, &[Card::IzzetCharm])
            .battlefield(P1, &[ISLAND, MOUNTAIN])
            .actions(&[
                THEM.casts(Card::IzzetCharm),
                THEM.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                THEM.targets(BEARS),
                ME.casts(MEDDLING),
                ME.x(1),
                Resolve,
                THEM.passes(),
                ME.casts(BOLT),
                ME.targets(BEARS),
                ME.has(Zone::Graveyard, BEARS, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                upkeep(4),
                Resolve,
                stack(1),
                Resolve,
                ME.controls(Prop::Flier, 1),
                THEM.has(Zone::Graveyard, Card::IzzetCharm, 1),
            ]),
        // The mode is the one that deals 2 damage, not the one that draws two cards.
        TABLE
            .titled("a delayed Izzet Charm deals its damage")
            .at(2, P1, TurnStep::PostcombatMain)
            .interaction(&[Card::IzzetCharm])
            .hand(P0, &[MEDDLING])
            .battlefield(P0, &[ISLAND, ISLAND])
            .hand(P1, &[Card::IzzetCharm])
            .battlefield(P1, &[ISLAND, MOUNTAIN, BEARS])
            .actions(&[
                THEM.casts(Card::IzzetCharm),
                THEM.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                ME.casts(MEDDLING),
                THEM.controls(BEARS, 1),
                advance_to(4, TurnStep::Upkeep),
                Resolve,
                Resolve,
                THEM.controls(BEARS, 0),
                THEM.has_cards(Zone::Hand, 0),
            ]),
        // The player who controlled the spell puts it back at their own upkeep, though they
        // don't own it.
        TABLE
            .titled("a stolen spell comes back for the player who controlled it")
            .interaction(&[Card::Aethersnatch])
            .hand(P0, &[MEDDLING, BEARS])
            .hand(P1, &[Card::Aethersnatch])
            .battlefield(P0, &[ISLAND, ISLAND, Card::Forest, Card::Forest])
            .battlefield(P1, &[ISLAND; 6])
            .at(1, P0, TurnStep::PrecombatMain)
            .actions(&[
                ME.casts(BEARS),
                ME.passes(),
                THEM.casts(Card::Aethersnatch),
                Resolve,
                ME.casts(MEDDLING),
                Resolve,
                ME.has(Zone::Exile, BEARS, 1),
                upkeep(2),
                Resolve,
                Resolve,
                THEM.controls(BEARS, 1),
                ME.controls(BEARS, 0),
            ]),
    ];
}
