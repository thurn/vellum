//! Turn structure ([CR 500](https://yawgatog.com/resources/magic-rules/#R500)).

use vellum_card::TimeOfDay;
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, it_is, stack};

use crate::names::{EVOLVING_WILDS, ISLAND, PLAINS, TEFERIS_PROTECTION, THE_ONE_RING};
use crate::{names, props};

mod added_steps;
mod combat_control;
mod extra_combats;
mod skipped_combats;
mod skipped_extra_turns;

pub use combat_control::COMBAT_CONTROL;

/// "The affected player is controlled during the entire turn" ([CR 724.1]).
///
/// [CR 724.1]: https://yawgatog.com/resources/magic-rules/#R7241
pub const CONTROLLED_TURN: &[Scenario] = &[Scenario::new("the control ends with the turn")
    .at(1, P0, TurnStep::PostcombatMain)
    .battlefield(
        P0,
        &[
            names::MINDSLAVER,
            names::ISLAND,
            names::ISLAND,
            names::ISLAND,
            names::ISLAND,
            props::VANILLA.card,
        ],
    )
    .battlefield(P1, &[names::PLAINS, props::FLIER.card])
    .hand(P1, &[props::SORCERY.card])
    .library(P0, &[names::ISLAND, names::ISLAND])
    .library(P1, &[names::ISLAND, names::ISLAND])
    .actions(&[
        ME.activates(names::MINDSLAVER, 0),
        ME.targets_player(THEM),
        Resolve,
        advance_to(2, TurnStep::PrecombatMain),
        // Passing, playing P1's Island, or casting P1's Oust.
        ME.deciding(DecisionKind::Priority, 3),
        advance_to(2, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.done_attacking(),
        // In their own turn P0 decides for themself, as ever.
        advance_to(3, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.done_attacking(),
        advance_to(4, TurnStep::PrecombatMain),
        THEM.casts(props::SORCERY.card),
        THEM.targets(props::VANILLA.card),
        Resolve,
        ME.has(Zone::Library, props::VANILLA.card, 1),
        ME.life(23),
    ])];

/// The starting player skips their first draw, so with equally sized libraries the player
/// on the draw runs out first.
pub const FIRST_DRAW: &[Scenario] = &[Scenario::new("the player on the draw decks first")
    .at(1, P0, TurnStep::Upkeep)
    .hand(P0, &[names::ISLAND])
    .hand(P1, &[names::PLAINS])
    .library(P0, &[names::ISLAND])
    .library(P1, &[names::PLAINS])
    .actions(&[
        advance_to(1, TurnStep::PrecombatMain),
        ME.has_cards(Zone::Hand, 1),
        advance_to(2, TurnStep::PrecombatMain),
        THEM.has_cards(Zone::Hand, 2),
        advance_to(3, TurnStep::PrecombatMain),
        ME.has_cards(Zone::Hand, 2),
        advance_to(3, TurnStep::End),
        ME.passes(),
        vellum_scenario_types::wins(ME),
    ])];

/// Only the active player can play a land, only in their main phase with an empty stack,
/// and by default only once per turn.
pub const LAND_PLAY: &[Scenario] = &[Scenario::new("players get one land play on their own turn")
    .interaction(&[names::LIGHTNING_BOLT])
    .hand(P0, &[names::ISLAND, names::PLAINS])
    .hand(P1, &[names::ISLAND, names::PLAINS, names::LIGHTNING_BOLT])
    .battlefield(P1, &[names::MOUNTAIN])
    .library(P1, &[names::ISLAND])
    .actions(&[
        ME.deciding(DecisionKind::Priority, 3),
        ME.plays(names::ISLAND),
        advance_to(1, TurnStep::PostcombatMain),
        ME.deciding(DecisionKind::Priority, 1),
        ME.has(Zone::Hand, names::PLAINS, 1),
        ME.passes(),
        // The opponent can cast Lightning Bolt, which exposes their priority during this
        // main phase. Their lands are unavailable.
        THEM.deciding(DecisionKind::Priority, 2),
        THEM.passes(),
        advance_to(2, TurnStep::Upkeep),
        THEM.deciding(DecisionKind::Priority, 2),
        advance_to(2, TurnStep::PrecombatMain),
        THEM.plays(names::PLAINS),
        advance_to(2, TurnStep::PostcombatMain),
        THEM.deciding(DecisionKind::Priority, 2),
        ME.controls(names::ISLAND, 1),
        THEM.controls(names::PLAINS, 1),
    ])];

/// In cleanup the active player chooses cards to discard until their hand has seven.
pub const CLEANUP: &[Scenario] = &[
    Scenario::new("only the active player discards down to seven")
        .at(1, P0, TurnStep::End)
        .hand(P0, &[names::ISLAND; 9])
        .hand(P1, &[names::PLAINS; 8])
        .library(P1, &[names::PLAINS])
        .actions(&[
            advance_to(2, TurnStep::Upkeep),
            ME.has_cards(Zone::Hand, 7),
            ME.has_cards(Zone::Graveyard, 2),
            THEM.has_cards(Zone::Hand, 8),
            THEM.has_cards(Zone::Graveyard, 0),
        ]),
];

/// "Those creatures don't untap during their controller's next untap step" ([CR 502.3]):
/// "effects can keep one or more of a player's permanents from untapping." Frost Breath taps
/// both of the opponent's creatures in their own turn. Their controller's next untap step,
/// in turn 4, leaves them tapped, and the one after, in turn 6, untaps them as usual. A
/// target that was tapped already stays tapped and skips that untap step all the same, as
/// the card's ruling says.
///
/// [CR 502.3]: https://yawgatog.com/resources/magic-rules/#R5023
pub const SKIPPED_UNTAP: &[Scenario] = &[
    Scenario::new("Frost Breath's creatures skip one untap step and untap in the next")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
        .hand(P0, &[names::FROST_BREATH])
        .battlefield(P1, &[props::VANILLA.card, props::FLIER.card])
        .library(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
        .library(P1, &[names::ISLAND, names::ISLAND, names::ISLAND])
        .actions(&[
            ME.casts(names::FROST_BREATH),
            ME.target_count(2),
            ME.targets(props::VANILLA.card),
            THEM.tapped(props::VANILLA.card, 1),
            THEM.tapped(props::FLIER.card, 1),
            advance_to(4, TurnStep::Upkeep),
            THEM.tapped(props::VANILLA.card, 1),
            THEM.tapped(props::FLIER.card, 1),
            advance_to(6, TurnStep::Upkeep),
            THEM.tapped(props::VANILLA.card, 0),
            THEM.tapped(props::FLIER.card, 0),
        ]),
    Scenario::new("Frost Breath's tapped target stays tapped through its next untap step")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
        .hand(P0, &[names::FROST_BREATH])
        .permanents(P1, &[Permanent::new(props::VANILLA.card).tapped()])
        .library(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
        .library(P1, &[names::ISLAND, names::ISLAND, names::ISLAND])
        .actions(&[
            ME.casts(names::FROST_BREATH),
            ME.target_count(1),
            THEM.tapped(props::VANILLA.card, 1),
            advance_to(4, TurnStep::Upkeep),
            THEM.tapped(props::VANILLA.card, 1),
            advance_to(6, TurnStep::Upkeep),
            THEM.tapped(props::VANILLA.card, 0),
        ]),
];

/// "If it's day and the previous turn's active player didn't cast any spells during that
/// turn, it becomes night" ([CR 502.2]). Outland Liberator's daybound makes it day as it
/// enters (see CR 702.145d). The spell that cast it keeps it day as the next turn begins.
/// The opponent casts nothing in their turn, so it becomes night as turn 3 begins, and the
/// Liberator transforms into Frenzied Trapbreaker.
///
/// [CR 502.2]: https://yawgatog.com/resources/magic-rules/#R5022
pub const DAY_BECOMES_NIGHT: &[Scenario] =
    &[
        Scenario::new("day becomes night after a turn without spells")
            .battlefield(P0, &[names::FOREST, names::FOREST])
            .hand(P0, &[names::OUTLAND_LIBERATOR])
            .library(P0, &[names::ISLAND, names::ISLAND])
            .library(P1, &[names::ISLAND, names::ISLAND])
            .actions(&[
                it_is(TimeOfDay::Neither),
                ME.casts(names::OUTLAND_LIBERATOR),
                Resolve,
                it_is(TimeOfDay::Day),
                advance_to(2, TurnStep::Upkeep),
                it_is(TimeOfDay::Day),
                ME.controls(names::OUTLAND_LIBERATOR, 1),
                advance_to(3, TurnStep::Upkeep),
                it_is(TimeOfDay::Night),
                ME.controls(names::FRENZIED_TRAPBREAKER, 1),
            ]),
    ];

/// "Activate only during your upkeep" ([CR 602.5]): "A player can't begin to activate an
/// ability that's prohibited from being activated." Augur il-Vec's sacrifice is offered in
/// its controller's upkeep, and not in their draw step.
///
/// [CR 602.5]: https://yawgatog.com/resources/magic-rules/#R6025
pub const UPKEEP_ACTIVATION: &[Scenario] = &[
    Scenario::new("Augur il-Vec is sacrificed in its controller's upkeep")
        .at(3, P0, TurnStep::Upkeep)
        .battlefield(P0, &[names::AUGUR_IL_VEC])
        .library(P0, &[names::PLAINS, names::PLAINS])
        .actions(&[
            ME.can_activate(names::AUGUR_IL_VEC, true),
            ME.activates(names::AUGUR_IL_VEC, 0),
            Resolve,
            ME.life(24),
            ME.has(Zone::Graveyard, names::AUGUR_IL_VEC, 1),
        ]),
    Scenario::new("Augur il-Vec is not offered outside its controller's upkeep")
        .at(3, P0, TurnStep::Upkeep)
        .battlefield(P0, &[names::AUGUR_IL_VEC])
        .library(P0, &[names::PLAINS, names::PLAINS])
        .actions(&[
            advance_to(3, TurnStep::Draw),
            ME.can_activate(names::AUGUR_IL_VEC, false),
            ME.controls(names::AUGUR_IL_VEC, 1),
        ]),
];

/// "The active player determines which permanents they control will untap" ([CR 502.3]):
/// Rubinia Soulsinger's controller may keep it tapped, and with it the creature it took "for
/// as long as you control Rubinia Soulsinger and Rubinia Soulsinger remains tapped". Kept
/// tapped through one untap step, Rubinia still holds the creature; untapped in the next, it
/// lets go of it before anyone receives priority.
///
/// [CR 502.3]: https://yawgatog.com/resources/magic-rules/#R5023
pub const KEEP_TAPPED: &[Scenario] =
    &[
        Scenario::new("Rubinia Soulsinger kept tapped holds the creature until it untaps")
            .battlefield(P0, &[names::RUBINIA_SOULSINGER])
            .battlefield(P1, &[props::VANILLA.card])
            .library(P0, &[names::ISLAND, names::ISLAND])
            .library(P1, &[names::ISLAND, names::ISLAND, names::ISLAND])
            .actions(&[
                ME.activates(names::RUBINIA_SOULSINGER, 1),
                ME.targets(props::VANILLA.card),
                Resolve,
                ME.controls(props::VANILLA.card, 1),
                advance_to(2, TurnStep::End),
                THEM.passes(),
                ME.picks_up_to(names::RUBINIA_SOULSINGER),
                ME.tapped(names::RUBINIA_SOULSINGER, 1),
                ME.controls(props::VANILLA.card, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(4, TurnStep::End),
                THEM.passes(),
                ME.done_picking(),
                ME.tapped(names::RUBINIA_SOULSINGER, 0),
                THEM.controls(props::VANILLA.card, 1),
            ]),
    ];

/// A defender can untap a prospective blocker after the attack, before declaring blocks.
/// The attacker takes the next turn too, so the bonus must expire before the
/// defender's next turn begins.
/// See [CR 601.3](https://yawgatog.com/resources/magic-rules/#R6013): "no rule or effect
/// prohibits that player from casting it."
pub const ATTACKED_THIS_STEP: &[Scenario] = &[Scenario::new(
    "Defiant Stand untaps and strengthens a creature after attackers are declared",
)
.interaction(&[names::CAPTURE_OF_JINGZHOU])
.hand(P0, &[names::CAPTURE_OF_JINGZHOU])
.battlefield(
    P0,
    &[
        props::VANILLA.card,
        names::ISLAND,
        names::ISLAND,
        names::ISLAND,
        names::ISLAND,
        names::ISLAND,
    ],
)
.permanents(
    P1,
    &[
        Permanent::new(names::PLAINS),
        Permanent::new(names::PLAINS),
        Permanent::new(props::FLIER.card).tapped(),
    ],
)
.hand(P1, &[names::DEFIANT_STAND])
.actions(&[
    ME.casts(names::CAPTURE_OF_JINGZHOU),
    Resolve,
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(props::VANILLA.card),
    THEM.casts(names::DEFIANT_STAND),
    THEM.targets(props::FLIER.card),
    THEM.chooses(DecisionKind::Blocker, props::FLIER.card),
    advance_to(1, TurnStep::DeclareBlockers),
    THEM.tapped(props::FLIER.card, 0),
    THEM.pt(props::FLIER.card, 4, 4),
    advance_to(2, TurnStep::Upkeep),
    THEM.pt(props::FLIER.card, 3, 1),
])];

// Both Rings have a burden counter, so whichever one leaves, its trigger must count it.
const RINGS: Scenario =
    Scenario::new("Both copies of The One Ring cost life when one phases in beside the other")
        .interaction(&[THE_ONE_RING, EVOLVING_WILDS])
        .hand(P0, &[TEFERIS_PROTECTION, THE_ONE_RING, EVOLVING_WILDS])
        .permanents(
            P0,
            &[Permanent::new(THE_ONE_RING).counters(CounterKind::Burden, 1)],
        )
        .battlefield(P0, &[PLAINS; 7])
        .library(P0, &[ISLAND; 8])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            // Phase out the first Ring while the second is still a spell.
            ME.casts(THE_ONE_RING),
            ME.casts(TEFERIS_PROTECTION),
            Resolve,
            Resolve,
            Resolve,
            ME.activates(THE_ONE_RING, 2),
            Resolve,
            // With a land we can sacrifice, both engines offer the last end-step
            // pass before asking which Ring to keep at upkeep.
            ME.plays(EVOLVING_WILDS),
            advance_to(2, TurnStep::End),
            THEM.passes(),
            ME.passes(),
            ME.picks(THE_ONE_RING),
            ME.controls(THE_ONE_RING, 1),
            ME.chooses(DecisionKind::TriggerOrder, THE_ONE_RING),
            stack(2),
            Resolve,
            ME.life(19),
            Resolve,
            ME.life(18),
        ]);

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (TEFERIS_PROTECTION, &[RINGS]),
    (names::MINDSLAVER, CONTROLLED_TURN),
    (skipped_extra_turns::NEXUS, skipped_extra_turns::SKIPPED),
    (skipped_extra_turns::NEXUS, skipped_extra_turns::EXILED),
    (added_steps::OBEKA, added_steps::UPKEEPS_AFTER_COMBAT),
    (combat_control::SECRET, COMBAT_CONTROL),
    (skipped_combats::RUSE, skipped_combats::SKIPPED),
    (extra_combats::NAJEELA, extra_combats::EXTRA_COMBATS),
    (extra_combats::NAJEELA, extra_combats::TOKEN_OF_ANOTHER_SEAT),
    (names::ISLAND, FIRST_DRAW),
    (names::ISLAND, LAND_PLAY),
    (names::PLAINS, CLEANUP),
    (names::FROST_BREATH, SKIPPED_UNTAP),
    (names::OUTLAND_LIBERATOR, DAY_BECOMES_NIGHT),
    (names::DEFIANT_STAND, ATTACKED_THIS_STEP),
    (names::AUGUR_IL_VEC, UPKEEP_ACTIVATION),
    (names::RUBINIA_SOULSINGER, KEEP_TAPPED),
];
