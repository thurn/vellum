//! Escalate paid with something other than mana ([CR 702.120a]): "For each mode you choose beyond
//! the first as you cast this spell, you pay an additional [cost]." Cards discarded and creatures
//! tapped, for one, two and three modes, for a free spell and beside convoke.
//!
//! [CR 702.120a]: https://yawgatog.com/resources/magic-rules/#R702120a

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Permanent, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const BRUTALITY: &str = names::COLLECTIVE_BRUTALITY;
const EFFORT: &str = names::COLLECTIVE_EFFORT;
const ELVES: &str = names::LLANOWAR_ELVES;
const REASON: &str = names::ABANDON_REASON;
const THRASHER: &str = names::PARTY_THRASHER;
const CREATURE: &str = props::GREEN_CREATURE.card;
const OMNISCIENCE: &str = names::OMNISCIENCE;
const DJINN: &str = names::MAHAMOTI_DJINN;
const BOLT: &str = names::LIGHTNING_BOLT;

/// The mode printed at `index`, counted from 0.
const fn mode(index: u8) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Number { n: index as u64 })
}

/// No more modes.
const NO_MORE: Action = ME.answers(DecisionKind::Mode, Pick::Pass);

/// P0 casts `card`'s face `face` with `costs`.
const fn cast(card: &'static str, face: FaceIx, costs: Castings) -> Action {
    Action::Cast {
        player: P0,
        card,
        face,
        costs,
    }
}

/// "Escalate—Discard a card.": one card for each mode beyond the first, all at once.
const ESCALATE_BY_DISCARDING: &[Scenario] = &[
    Scenario::new("Collective Brutality with three modes discards two cards")
        .interaction(&[BOLT])
        .hand(
            P0,
            &[BRUTALITY, names::ISLAND, names::FOREST, names::PLAINS],
        )
        .battlefield(P0, &[names::SWAMP, names::SWAMP])
        .hand(P1, &[BOLT])
        .battlefield(P1, &[CREATURE])
        .actions(&[
            ME.casts(BRUTALITY),
            mode(0),
            mode(1),
            mode(2),
            ME.picks(names::ISLAND),
            ME.picks(names::FOREST),
            ME.has(Zone::Hand, names::PLAINS, 1),
            ME.has(Zone::Graveyard, names::ISLAND, 1),
            ME.has(Zone::Graveyard, names::FOREST, 1),
            Resolve,
            THEM.has(Zone::Graveyard, BOLT, 1),
            THEM.has(Zone::Graveyard, CREATURE, 1),
            THEM.life(18),
            ME.life(22),
        ]),
    Scenario::new("Collective Brutality with one mode discards nothing")
        .hand(P0, &[BRUTALITY, names::ISLAND])
        .battlefield(P0, &[names::SWAMP, names::SWAMP])
        .actions(&[
            ME.casts(BRUTALITY),
            mode(2),
            NO_MORE,
            stack(1),
            ME.has(Zone::Hand, names::ISLAND, 1),
            Resolve,
            THEM.life(18),
            ME.life(22),
        ]),
    // The spell itself is on the stack, so it can't be the card discarded.
    Scenario::new("Collective Brutality with no other card in hand chooses one mode")
        .hand(P0, &[BRUTALITY])
        .battlefield(P0, &[names::SWAMP, names::SWAMP])
        .battlefield(P1, &[CREATURE])
        .actions(&[
            ME.casts(BRUTALITY),
            ME.deciding(DecisionKind::Mode, 3),
            mode(1),
            stack(1),
            Resolve,
            THEM.has(Zone::Graveyard, CREATURE, 1),
        ]),
    Scenario::new("Collective Brutality with one other card in hand chooses two modes at most")
        .hand(P0, &[BRUTALITY, names::ISLAND])
        .battlefield(P0, &[names::SWAMP, names::SWAMP])
        .battlefield(P1, &[CREATURE])
        .actions(&[
            ME.casts(BRUTALITY),
            mode(1),
            mode(2),
            stack(1),
            ME.has(Zone::Graveyard, names::ISLAND, 1),
            Resolve,
            THEM.has(Zone::Graveyard, CREATURE, 1),
            THEM.life(18),
        ]),
    // The madness ability triggers during the payment, and waits above the spell.
    Scenario::new("A card with madness discarded for escalate is offered above the spell")
        .interaction(&[REASON])
        .hand(P0, &[BRUTALITY, REASON])
        .battlefield(
            P0,
            &[names::SWAMP, names::SWAMP, names::MOUNTAIN, names::MOUNTAIN],
        )
        .battlefield(P1, &[CREATURE])
        .actions(&[
            ME.casts(BRUTALITY),
            mode(1),
            mode(2),
            stack(2),
            ME.has(Zone::Exile, REASON, 1),
            Resolve,
            ME.no(),
            ME.has(Zone::Graveyard, REASON, 1),
            THEM.life(18),
        ]),
    Scenario::new("Collective Brutality follows its other mode when its creature is gone")
        .interaction(&[BOLT])
        .hand(P0, &[BRUTALITY, names::ISLAND])
        .battlefield(P0, &[names::SWAMP, names::SWAMP])
        .hand(P1, &[BOLT])
        .battlefield(P1, &[CREATURE, names::MOUNTAIN])
        .actions(&[
            ME.casts(BRUTALITY),
            mode(1),
            mode(2),
            THEM.casts(BOLT),
            THEM.targets(CREATURE),
            Resolve,
            THEM.has(Zone::Graveyard, CREATURE, 1),
            THEM.life(18),
            ME.life(22),
        ]),
    // A copy isn't cast, so it discards nothing for the two modes it has.
    Scenario::new("A copy of Collective Brutality has its modes and discards nothing")
        .interaction(&[names::FORK])
        .hand(P0, &[BRUTALITY, names::FORK, names::ISLAND, names::FOREST])
        .battlefield(
            P0,
            &[names::SWAMP, names::SWAMP, names::MOUNTAIN, names::MOUNTAIN],
        )
        .battlefield(P1, &[DJINN])
        .actions(&[
            ME.casts(BRUTALITY),
            mode(1),
            mode(2),
            NO_MORE,
            ME.picks(names::ISLAND),
            ME.casts(names::FORK),
            Resolve,
            stack(2),
            ME.has(Zone::Hand, names::FOREST, 1),
        ]),
];

/// "If an effect allows you to cast a spell that has escalate without paying its mana cost, you
/// pay escalate costs for that spell if you choose more than one mode."
const ESCALATE_BY_DISCARDING_FOR_A_FREE_SPELL: &[Scenario] =
    &[
        Scenario::new("Collective Brutality cast for free discards for its second mode")
            .interaction(&[OMNISCIENCE])
            .hand(P0, &[BRUTALITY, names::ISLAND])
            .battlefield(P0, &[OMNISCIENCE])
            .battlefield(P1, &[CREATURE])
            .actions(&[
                cast(BRUTALITY, FaceIx::FRONT, Castings::FREE),
                mode(1),
                mode(2),
                ME.has(Zone::Graveyard, names::ISLAND, 1),
                Resolve,
                THEM.has(Zone::Graveyard, CREATURE, 1),
                THEM.life(18),
            ]),
    ];

/// "Escalate—Tap an untapped creature you control.": "You can tap any untapped creature you
/// control to pay the escalate cost, including one you haven't controlled continuously since the
/// beginning of the turn."
const ESCALATE_BY_TAPPING: &[Scenario] = &[
    Scenario::new("Collective Effort with three modes taps two creatures")
        .interaction(&[DJINN, OMNISCIENCE])
        .hand(P0, &[EFFORT])
        .battlefield(P0, &[names::PLAINS, names::PLAINS, names::PLAINS])
        .permanents(P0, &[Permanent::new(CREATURE).sick(); 2])
        .battlefield(P1, &[DJINN, OMNISCIENCE])
        .actions(&[
            ME.casts(EFFORT),
            mode(0),
            mode(1),
            mode(2),
            ME.targets_player(ME),
            ME.tapped(CREATURE, 2),
            ME.tapped(names::PLAINS, 3),
            Resolve,
            THEM.has(Zone::Graveyard, DJINN, 1),
            THEM.has(Zone::Graveyard, OMNISCIENCE, 1),
            ME.pt(CREATURE, 3, 3),
        ]),
    Scenario::new("Collective Effort with no untapped creature chooses one mode")
        .interaction(&[DJINN])
        .hand(P0, &[EFFORT])
        .battlefield(P0, &[names::PLAINS, names::PLAINS, names::PLAINS])
        .permanents(P0, &[Permanent::new(CREATURE).tapped()])
        .battlefield(P1, &[DJINN])
        .actions(&[
            ME.casts(EFFORT),
            ME.deciding(DecisionKind::Mode, 2),
            mode(0),
            stack(1),
            Resolve,
            THEM.has(Zone::Graveyard, DJINN, 1),
        ]),
    // The only creature makes the third mana, so none is left to tap for a second mode.
    Scenario::new("A creature tapped for mana can't also be tapped for escalate")
        .interaction(&[DJINN, ELVES])
        .hand(P0, &[EFFORT])
        .battlefield(P0, &[names::PLAINS, names::PLAINS, ELVES])
        .battlefield(P1, &[DJINN])
        .actions(&[
            ME.casts(EFFORT),
            mode(0),
            stack(1),
            Resolve,
            THEM.has(Zone::Graveyard, DJINN, 1),
        ]),
    Scenario::new("A creature that makes mana pays it while another is tapped for escalate")
        .interaction(&[DJINN, ELVES])
        .hand(P0, &[EFFORT])
        .battlefield(P0, &[names::PLAINS, names::PLAINS, ELVES, CREATURE])
        .battlefield(P1, &[DJINN])
        .actions(&[
            ME.casts(EFFORT),
            mode(0),
            mode(2),
            ME.targets_player(ME),
            ME.tapped(ELVES, 1),
            ME.tapped(CREATURE, 1),
            Resolve,
            THEM.has(Zone::Graveyard, DJINN, 1),
            ME.pt(CREATURE, 3, 3),
        ]),
];

/// "If an effect allows you to cast a spell that has escalate without paying its mana cost, you
/// pay escalate costs for that spell if you choose more than one mode."
const ESCALATE_BY_TAPPING_FOR_A_FREE_SPELL: &[Scenario] =
    &[
        Scenario::new("Collective Effort cast for free taps a creature for its second mode")
            .interaction(&[OMNISCIENCE, DJINN])
            .hand(P0, &[EFFORT])
            .battlefield(P0, &[OMNISCIENCE, CREATURE])
            .battlefield(P1, &[DJINN])
            .actions(&[
                cast(EFFORT, FaceIx::FRONT, Castings::FREE),
                mode(0),
                mode(2),
                ME.targets_player(ME),
                ME.tapped(CREATURE, 1),
                Resolve,
                THEM.has(Zone::Graveyard, DJINN, 1),
                ME.pt(CREATURE, 3, 3),
            ]),
    ];

/// Convoke is paid with the mana, before escalate, so it leaves a creature for each extra mode.
const CONVOKE_LEAVES_A_CREATURE_FOR_ESCALATE: &[Scenario] =
    &[
        Scenario::new("Convoke for Collective Effort leaves a creature to tap for escalate")
            .interaction(&[EFFORT, DJINN])
            .at(2, P1, TurnStep::End)
            .battlefield(P0, &[THRASHER, CREATURE, names::PLAINS, names::PLAINS])
            .battlefield(P1, &[DJINN])
            .hand(P0, &[names::ISLAND])
            .library(P0, &[names::ISLAND, EFFORT, names::ISLAND])
            .actions(&[
                advance_to(3, TurnStep::PrecombatMain),
                Resolve,
                ME.yes(),
                ME.picks(EFFORT),
                ME.casts(EFFORT),
                mode(0),
                mode(2),
                ME.targets_player(ME),
                ME.tapped(THRASHER, 1),
                ME.tapped(CREATURE, 1),
                Resolve,
                THEM.has(Zone::Graveyard, DJINN, 1),
                ME.pt(CREATURE, 3, 3),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (BRUTALITY, ESCALATE_BY_DISCARDING),
    (BRUTALITY, ESCALATE_BY_DISCARDING_FOR_A_FREE_SPELL),
    (EFFORT, ESCALATE_BY_TAPPING),
    (EFFORT, ESCALATE_BY_TAPPING_FOR_A_FREE_SPELL),
    (THRASHER, CONVOKE_LEAVES_A_CREATURE_FOR_ESCALATE),
];
