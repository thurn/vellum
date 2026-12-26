//! What a permanent did with another object earlier in the turn: a creature "dealt damage this turn
//! by a Spider you controlled" ([`vellum_card::Filter::DealtDamageByMatchingThisTurn`]), one that
//! "blocked or was blocked by a legendary creature this turn"
//! ([`vellum_card::Filter::BlockedOrBlockedByMatchingThisTurn`]), one that "blocked this turn"
//! ([`vellum_card::Filter::BlockedThisTurn`]) and one that "dealt combat damage
//! to you this turn" ([`vellum_card::Filter::DealtCombatDamageToYouThisTurn`]). The copy that
//! Shelob makes also "loses all other card types" ([`vellum_card::CopyChange::SetCardTypes`]).

use vellum_card::Subtype;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const SHELOB: &str = names::SHELOB_CHILD_OF_UNGOLIANT;
const WITCH_KING: &str = names::WITCH_KING_OF_ANGMAR;
const CANNOT_PASS: &str = names::YOU_CANNOT_PASS;
const BARRAGE: &str = names::SIZZLING_BARRAGE;

/// A 2/4 Spider.
const SPIDER: &str = names::GIANT_SPIDER;
/// A legendary 2/2.
const LEGEND: &str = names::ISAMARU_HOUND_OF_KONDA;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const BOLT: &str = names::LIGHTNING_BOLT;
const SHOCK: &str = names::SHOCK;
const FOREST: &str = names::FOREST;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const CLOUDSHIFT: &str = names::CLOUDSHIFT;
const THOPTER: &str = props::COLORLESS_CREATURE.card;

/// Whether player 0 can cast Sizzling Barrage from their hand.
const fn can_barrage(available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Hand,
        card: BARRAGE,
        available,
    })
}

/// The copy is a Food artifact and nothing else, and the source of the damage is read as it deals
/// it: a Spider that has died since still counts, and another player's Spider never does.
pub const DAMAGED_BY_YOUR_SPIDER: &[Scenario] = &[
    Scenario::new("Shelob makes a Food of a creature that a Spider's combat damage killed")
        .battlefield(P0, &[SHELOB, SPIDER, FOREST, FOREST])
        .battlefield(P1, &[BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SPIDER),
            ME.done_attacking(),
            Action::choose(P1, DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.controls(BEARS, 1),
            ME.creature(BEARS, false),
            ME.has_subtype(BEARS, Subtype::Food, true),
            ME.has_subtype(BEARS, Subtype::Bear, false),
        ]),
    Scenario::new("The Food that Shelob makes is sacrificed for 3 life")
        .battlefield(P0, &[SHELOB, SPIDER, FOREST, FOREST])
        .battlefield(P1, &[BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SPIDER),
            ME.done_attacking(),
            Action::choose(P1, DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.controls(BEARS, 1),
            ME.activates_granted(BEARS, 0),
            Resolve,
            ME.life(23),
            ME.controls(BEARS, 0),
        ]),
    Scenario::new("Shelob makes nothing of a creature that no Spider damaged")
        .interaction(&[BOLT])
        .battlefield(P0, &[SHELOB, SPIDER, MOUNTAIN])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            stack(0),
            ME.controls(BEARS, 0),
        ]),
    Scenario::new("Shelob makes nothing of a creature that an opponent's Spider damaged")
        .battlefield(P0, &[SHELOB, BEARS])
        .battlefield(P1, &[SPIDER])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            Action::choose(P1, DecisionKind::Blocker, SPIDER),
            advance_to(1, TurnStep::PostcombatMain),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.controls(BEARS, 0),
        ]),
    Scenario::new("Shelob counts the damage of a Spider that died before she entered")
        .interaction(&[BOLT, SHOCK])
        .battlefield(
            P0,
            &[
                SPIDER, MOUNTAIN, MOUNTAIN, FOREST, FOREST, FOREST, SWAMP, SWAMP, SWAMP,
            ],
        )
        .battlefield(P1, &[GIANT])
        .hand(P0, &[SHELOB, BOLT, SHOCK])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SPIDER),
            ME.passes(),
            Action::choose(P1, DecisionKind::Blocker, GIANT),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(BOLT),
            ME.targets(SPIDER),
            Resolve,
            ME.has(Zone::Graveyard, SPIDER, 1),
            ME.casts(SHELOB),
            Resolve,
            ME.casts(SHOCK),
            ME.targets(GIANT),
            Resolve,
            stack(1),
            Resolve,
            ME.controls(GIANT, 1),
            ME.has_subtype(GIANT, Subtype::Food, true),
        ]),
];

/// The other creature is read as the blocks are declared: it counts after it has died, and only
/// a creature that was in a block with it is a target.
pub const BLOCKED_A_LEGEND: &[Scenario] = &[
    Scenario::new("You Cannot Pass! destroys the creature that blocked a legendary creature")
        .battlefield(P0, &[LEGEND, BEARS, PLAINS])
        .battlefield(P1, &[GIANT, SPIDER])
        .hand(P0, &[CANNOT_PASS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(LEGEND),
            ME.attacks_with(BEARS),
            Action::choose(P1, DecisionKind::Blocker, GIANT),
            Action::choose(P1, DecisionKind::BlockTarget, LEGEND),
            Action::choose(P1, DecisionKind::Blocker, SPIDER),
            Action::choose(P1, DecisionKind::BlockTarget, BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            ME.has(Zone::Graveyard, LEGEND, 1),
            ME.casts(CANNOT_PASS),
            Resolve,
            THEM.has(Zone::Graveyard, GIANT, 1),
            THEM.controls(SPIDER, 1),
        ]),
    Scenario::new("You Cannot Pass! destroys the creature that a legendary creature blocked")
        .battlefield(P0, &[GIANT, SPIDER])
        .battlefield(P1, &[LEGEND, PLAINS])
        .hand(P1, &[CANNOT_PASS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GIANT),
            ME.attacks_with(SPIDER),
            Action::choose(P1, DecisionKind::Blocker, LEGEND),
            Action::choose(P1, DecisionKind::BlockTarget, GIANT),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has(Zone::Graveyard, LEGEND, 1),
            ME.passes(),
            THEM.casts(CANNOT_PASS),
            ME.has(Zone::Graveyard, GIANT, 1),
            ME.controls(SPIDER, 1),
        ]),
];

/// A blocker counts after combat too. The attacker that was blocked did not block, and a blocker
/// that left and returned is a new object that has not.
pub const BLOCKED: &[Scenario] = &[
    Scenario::new("Sizzling Barrage after combat hits only the creature that blocked")
        .battlefield(P0, &[SPIDER, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[GIANT, BEARS])
        .hand(P0, &[BARRAGE])
        .actions(&[
            can_barrage(false),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SPIDER),
            Action::choose(P1, DecisionKind::Blocker, GIANT),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::PostcombatMain),
            ME.casts(BARRAGE),
            Resolve,
            THEM.has(Zone::Graveyard, GIANT, 1),
            THEM.controls(BEARS, 1),
            ME.controls(SPIDER, 1),
        ]),
    Scenario::new("Sizzling Barrage has no target once the blocker has left and returned")
        .interaction(&[CLOUDSHIFT])
        .battlefield(P0, &[SPIDER, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[GIANT, PLAINS])
        .hand(P0, &[BARRAGE, THOPTER])
        .hand(P1, &[CLOUDSHIFT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(SPIDER),
            THEM.passes(),
            Action::choose(P1, DecisionKind::Blocker, GIANT),
            advance_to(1, TurnStep::PostcombatMain),
            can_barrage(true),
            ME.passes(),
            THEM.casts(CLOUDSHIFT),
            Resolve,
            THEM.controls(GIANT, 1),
            // The Thopter in hand keeps the player's priority, which the question needs.
            can_barrage(false),
        ]),
];

/// Only a creature that dealt the damage to the Witch-king's controller may be sacrificed.
pub const DEALT_COMBAT_DAMAGE_TO_YOU: &[Scenario] = &[
    Scenario::new("Witch-king of Angmar has an attacker that damaged you sacrificed")
        .at(2, P1, TurnStep::PrecombatMain)
        .permanents(P0, &[Permanent::new(WITCH_KING).tapped()])
        .battlefield(P1, &[BEARS, GIANT, SPIDER])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEARS),
            THEM.attacks_with(GIANT),
            THEM.done_attacking(),
            advance_to(2, TurnStep::CombatDamage),
            ME.life(15),
            stack(1),
            Resolve,
            THEM.deciding(DecisionKind::ChooseObject, 2),
            THEM.picks(BEARS),
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.controls(GIANT, 1),
            THEM.controls(SPIDER, 1),
            ME.ring_level(1),
            ME.ring_bearer(Some(WITCH_KING)),
        ]),
    Scenario::new("Witch-king of Angmar has no blocked attacker sacrificed")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[SPIDER])
        .permanents(P0, &[Permanent::new(WITCH_KING).tapped()])
        .battlefield(P1, &[BEARS, GIANT])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEARS),
            THEM.attacks_with(GIANT),
            ME.chooses(DecisionKind::Blocker, SPIDER),
            ME.chooses(DecisionKind::BlockTarget, GIANT),
            advance_to(2, TurnStep::CombatDamage),
            ME.life(18),
            Resolve,
            ME.picks(WITCH_KING),
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.controls(GIANT, 1),
            ME.ring_bearer(Some(WITCH_KING)),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (SHELOB, DAMAGED_BY_YOUR_SPIDER),
    (CANNOT_PASS, BLOCKED_A_LEGEND),
    (BARRAGE, BLOCKED),
    (WITCH_KING, DEALT_COMBAT_DAMAGE_TO_YOU),
];
