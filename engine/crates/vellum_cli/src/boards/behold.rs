//! Boards that behold a Dragon as a spell is cast, and that choose a Siege's side as it enters.

use vellum_card_names::names::{
    BRAINSTORM, COUNTERSPELL, DRAGON_HATCHLING, FOREST, GRIZZLY_BEARS, HOLLOWMURK_SIEGE, ISLAND,
    MOUNTAIN, OSSEOUS_EXHALE, PEARLED_UNICORN, PLAINS, SHIVAN_DRAGON, SWAMP, WILD_UNRAVELING,
};
use vellum_engine::{DecisionKind, Seat, TurnStep};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};

use super::shorthand::{LANDS, cast_with_option, choose};

/// The attack of `player`'s Grizzly Bears and Pearled Unicorn, after which the other player has
/// priority.
const fn attack(player: Seat) -> [Action; 2] {
    [
        choose(player, DecisionKind::Attacker, GRIZZLY_BEARS),
        choose(player, DecisionKind::Attacker, PEARLED_UNICORN),
    ]
}

/// The attack, then `caster` casts Osseous Exhale beholding `dragon`, at the Grizzly Bears.
const fn beholds(attacker: Seat, caster: Seat, dragon: &'static str) -> [Action; 5] {
    let [bears, unicorn] = attack(attacker);
    [
        bears,
        unicorn,
        cast_with_option(caster, OSSEOUS_EXHALE),
        choose(caster, DecisionKind::Target, GRIZZLY_BEARS),
        choose(caster, DecisionKind::ChooseObject, dragon),
    ]
}

const ATTACKED: &[Action] = &attack(P1);
const ASKED_WHICH: &[Action] = {
    const CAST: [Action; 5] = beholds(P1, P0, SHIVAN_DRAGON);
    CAST.split_at(4).0
};
const YOU_BEHOLD: &[Action] = &beholds(P1, P0, SHIVAN_DRAGON);
const YOU_BEHOLD_ON_TABLE: &[Action] = &beholds(P1, P0, DRAGON_HATCHLING);
const THEY_BEHOLD: &[Action] = &beholds(P0, P1, SHIVAN_DRAGON);
const THEY_BEHOLD_ON_TABLE: &[Action] = &beholds(P0, P1, DRAGON_HATCHLING);

/// `attacker` attacks with two creatures. The other player has Osseous Exhale, a Dragon on the
/// table and another in hand, and the attacker can answer it with an instant.
const fn exhale(name: &'static str, attacker: Seat, caster: Seat) -> Scenario {
    Scenario::new(name)
        .at(3, attacker, TurnStep::BeginningOfCombat)
        .battlefield(attacker, &[GRIZZLY_BEARS, PEARLED_UNICORN, ISLAND])
        .hand(attacker, &[BRAINSTORM])
        .battlefield(caster, &[PLAINS, PLAINS, DRAGON_HATCHLING])
        .hand(caster, &[OSSEOUS_EXHALE, MOUNTAIN, SHIVAN_DRAGON])
        .library(P0, LANDS)
        .library(P1, LANDS)
}

/// `player` casts Hollowmurk Siege, which resolves and asks for its word.
const fn siege(player: Seat) -> [Action; 2] {
    [Action::cast(player, HOLLOWMURK_SIEGE), Action::Resolve]
}

/// `player` chooses the word at `n`: Sultai, then Abzan.
const fn word(player: Seat, n: u64) -> Action {
    Action::answer(player, DecisionKind::Mode, Pick::Number { n })
}

const SIEGE_ENTERS: &[Action] = &siege(P0);
const SIEGES: &[Action] = &{
    let [cast, resolve] = siege(P0);
    [cast, resolve, word(P0, 0), cast, resolve, word(P0, 1)]
};
const THEIR_SIEGE: &[Action] = &{
    let [cast, resolve] = siege(P1);
    [cast, resolve, word(P1, 0)]
};

pub(super) const BEHOLD: &[Scenario] = &[
    exhale("behold-optional", P1, P0).actions(ATTACKED),
    exhale("behold-pick", P1, P0).actions(ASKED_WHICH),
    exhale("behold-from-hand", P1, P0).actions(YOU_BEHOLD),
    exhale("behold-on-table", P1, P0).actions(YOU_BEHOLD_ON_TABLE),
    exhale("behold-from-hand-opponent", P0, P1).actions(THEY_BEHOLD),
    exhale("behold-on-table-opponent", P0, P1).actions(THEY_BEHOLD_ON_TABLE),
    // Wild Unraveling asks which additional cost to pay, blight 2 or {1}.
    Scenario::new("additional-cost")
        .at(3, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[GRIZZLY_BEARS, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[WILD_UNRAVELING, COUNTERSPELL])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[BRAINSTORM])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P1, BRAINSTORM),
            Action::cast(P0, WILD_UNRAVELING),
        ]),
    Scenario::new("siege-chooser")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[SWAMP, FOREST, GRIZZLY_BEARS])
        .hand(P0, &[HOLLOWMURK_SIEGE, ISLAND])
        .battlefield(P1, &[ISLAND, PEARLED_UNICORN])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(SIEGE_ENTERS),
    Scenario::new("sieges-chosen")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[SWAMP, FOREST, SWAMP, FOREST, GRIZZLY_BEARS])
        .hand(P0, &[HOLLOWMURK_SIEGE, HOLLOWMURK_SIEGE, ISLAND])
        .battlefield(P1, &[ISLAND, PEARLED_UNICORN])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(SIEGES),
    Scenario::new("siege-chosen-opponent")
        .at(3, P1, TurnStep::PrecombatMain)
        .battlefield(P1, &[SWAMP, FOREST, GRIZZLY_BEARS])
        .hand(P1, &[HOLLOWMURK_SIEGE, ISLAND])
        .battlefield(P0, &[ISLAND, PEARLED_UNICORN])
        .hand(P0, &[BRAINSTORM])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(THEIR_SIEGE),
];
