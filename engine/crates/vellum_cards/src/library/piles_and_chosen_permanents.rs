//! Permanents separated into two piles of which their controller chooses one
//! ([`vellum_card::ChoiceEffect::SeparatePermanents`]), a permanent another chooses as it enters
//! ([`vellum_card::Rewrite::ChoosePermanent`]), the sum of a creature's power and toughness
//! ([`vellum_card::Stat::PowerPlusToughness`]) and mana for kicked spells
//! ([`vellum_card::Filter::WasKicked`]).

use vellum_card::Castings;
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use super::piles::{takes_face_down, takes_face_up};
use crate::{names, props};

const LILIANA: &str = names::LILIANA_OF_THE_VEIL;
const PITLORD: &str = names::TYRANNICAL_PITLORD;
const CUT_DOWN: &str = names::CUT_DOWN;
const VOLSHE: &str = names::VOLSHE_TIDETURNER;
const PRODIGY: &str = names::VINESHAPER_PRODIGY;
const CHALICE: &str = names::EVERFLOWING_CHALICE;
const ELITE: &str = names::ENCLAVE_ELITE;
const UNSUMMON: &str = names::UNSUMMON;
const CONTROL_MAGIC: &str = names::CONTROL_MAGIC;
#[cfg(test)]
const EDICT: &str = names::CRUEL_EDICT;
const GROWTH: &str = names::BATTLEGROWTH;
/// A 2/2.
const BEARS: &str = props::GREEN_CREATURE.card;
/// A 3/3.
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
/// A 3/2.
const BLADE: &str = props::FLASH_CREATURE.card;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;

const SEPARATING: Scenario = Scenario::new("separating")
    .permanents(
        P0,
        &[Permanent::new(LILIANA).counters(CounterKind::Loyalty, 7)],
    )
    .battlefield(P1, &[BEARS, WOLF, FOREST]);

/// Either pile may be empty (see [CR 700.3d]): "A pile can contain zero or more objects."
///
/// [CR 700.3d]: https://yawgatog.com/resources/magic-rules/#R7003d
const PILES: &[Scenario] = &[
    SEPARATING
        .titled("Liliana of the Veil's target sacrifices the first pile")
        .actions(&[
            ME.activates(LILIANA, 2),
            ME.targets_player(THEM),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.picks_up_to(FOREST),
            ME.done_picking(),
            takes_face_down(THEM),
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.has(Zone::Graveyard, FOREST, 1),
            THEM.controls(WOLF, 1),
            ME.has_loyalty(LILIANA, 1),
        ]),
    SEPARATING
        .titled("Liliana of the Veil's target sacrifices the second pile")
        .actions(&[
            ME.activates(LILIANA, 2),
            ME.targets_player(THEM),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.picks_up_to(FOREST),
            ME.done_picking(),
            takes_face_up(THEM),
            THEM.has(Zone::Graveyard, WOLF, 1),
            THEM.controls(BEARS, 1),
            THEM.controls(FOREST, 1),
        ]),
    SEPARATING
        .titled("Liliana of the Veil's target sacrifices nothing by choosing an empty pile")
        .actions(&[
            ME.activates(LILIANA, 2),
            ME.targets_player(THEM),
            Resolve,
            ME.done_picking(),
            takes_face_down(THEM),
            THEM.has_cards(Zone::Graveyard, 0),
            THEM.controls(WOLF, 1),
        ]),
    Scenario::new("Liliana of the Veil's controller may separate their own permanents")
        .permanents(
            P0,
            &[Permanent::new(LILIANA).counters(CounterKind::Loyalty, 7)],
        )
        .battlefield(P0, &[BEARS, WOLF])
        .battlefield(P1, &[FOREST])
        .actions(&[
            ME.activates(LILIANA, 2),
            ME.targets_player(ME),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.done_picking(),
            takes_face_down(ME),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.controls(WOLF, 1),
            ME.controls(LILIANA, 1),
            THEM.controls(FOREST, 1),
        ]),
];

const DEMON: Scenario = Scenario::new("demon")
    .battlefield(
        P0,
        &[
            SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, ISLAND, BEARS, WOLF,
        ],
    )
    .hand(P0, &[PITLORD, UNSUMMON]);

/// The first of the rulings: the bonus stays under another player's control.
const STOLEN: Scenario = DEMON
    .titled("Tyrannical Pitlord's chosen creature keeps the bonus under another player's control")
    .interaction(&[CONTROL_MAGIC])
    .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, BEARS])
    .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND])
    .hand(P0, &[PITLORD])
    .hand(P1, &[CONTROL_MAGIC])
    .actions(&[
        ME.casts(PITLORD),
        Resolve,
        // The Bears are the only other creature, so nothing is asked.
        ME.passes(),
        ME.done_attacking(),
        advance_to(2, TurnStep::PrecombatMain),
        THEM.casts(CONTROL_MAGIC),
        THEM.targets(BEARS),
        Resolve,
        THEM.pt(BEARS, 5, 5),
    ]);

/// The other: the chosen creature is not sacrificed while another player controls it. `XMage` and
/// Forge both sacrifice it, so neither plays this.
#[cfg(test)]
pub(crate) const STOLEN_AND_LEFT_ALONE: Scenario = DEMON
    .titled("Tyrannical Pitlord's chosen creature is not sacrificed under another player's control")
    .interaction(&[EDICT, CONTROL_MAGIC])
    .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, BEARS])
    .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND, SWAMP, SWAMP])
    .hand(P0, &[PITLORD])
    .hand(P1, &[CONTROL_MAGIC, EDICT])
    .actions(&[
        ME.casts(PITLORD),
        Resolve,
        // The Bears are the only other creature, so nothing is asked.
        ME.passes(),
        ME.done_attacking(),
        advance_to(2, TurnStep::PrecombatMain),
        THEM.casts(CONTROL_MAGIC),
        THEM.targets(BEARS),
        Resolve,
        THEM.pt(BEARS, 5, 5),
        THEM.casts(EDICT),
        Resolve,
        ME.has(Zone::Graveyard, PITLORD, 1),
        Resolve,
        THEM.controls(BEARS, 1),
        THEM.pt(BEARS, 2, 2),
    ]);

/// Tyrannical Pitlord chooses one creature as it enters, and its other abilities follow that one.
const CHOSEN: &[Scenario] = &[
    DEMON
        .titled("Tyrannical Pitlord's chosen creature has the bonus and is sacrificed")
        .interaction(&[UNSUMMON])
        .actions(&[
            ME.casts(PITLORD),
            Resolve,
            ME.picks(BEARS),
            // The choice uses no stack.
            stack(0),
            ME.pt(BEARS, 5, 5),
            ME.pt(WOLF, 3, 3),
            ME.pt(PITLORD, 6, 6),
            ME.casts(UNSUMMON),
            ME.targets(PITLORD),
            Resolve,
            ME.pt(BEARS, 2, 2),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.controls(WOLF, 1),
        ]),
    Scenario::new("Tyrannical Pitlord with no other creature chooses none")
        .interaction(&[UNSUMMON])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, ISLAND])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[PITLORD, UNSUMMON])
        .actions(&[
            ME.casts(PITLORD),
            Resolve,
            ME.pt(PITLORD, 6, 6),
            THEM.pt(BEARS, 2, 2),
            ME.casts(UNSUMMON),
            ME.targets(PITLORD),
            Resolve,
            Resolve,
            THEM.controls(BEARS, 1),
        ]),
    DEMON
        .titled("Tyrannical Pitlord's creature that returned is no longer the chosen one")
        .interaction(&[UNSUMMON])
        .battlefield(
            P0,
            &[
                SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, ISLAND, FOREST, FOREST, BEARS, WOLF,
            ],
        )
        .actions(&[
            ME.casts(PITLORD),
            Resolve,
            ME.picks(BEARS),
            ME.casts(UNSUMMON),
            ME.targets(BEARS),
            Resolve,
            ME.casts(BEARS),
            Resolve,
            ME.pt(BEARS, 2, 2),
        ]),
    STOLEN,
];

/// The target is checked again as the spell resolves (see CR 608.2b).
const TOTALS: &[Scenario] = &[
    Scenario::new("Cut Down counts power and toughness together")
        .battlefield(P0, &[SWAMP])
        .battlefield(P1, &[BLADE, WOLF, BEARS])
        .hand(P0, &[CUT_DOWN])
        .actions(&[
            ME.casts(CUT_DOWN),
            ME.deciding(DecisionKind::Target, 2),
            ME.targets(BLADE),
            Resolve,
            THEM.has(Zone::Graveyard, BLADE, 1),
        ]),
    Scenario::new("Cut Down doesn't destroy a creature that grew past the total")
        .interaction(&[GROWTH])
        .battlefield(P0, &[SWAMP])
        .battlefield(P1, &[BLADE, BEARS, FOREST])
        .hand(P0, &[CUT_DOWN])
        .hand(P1, &[GROWTH])
        .actions(&[
            ME.casts(CUT_DOWN),
            ME.targets(BLADE),
            THEM.casts(GROWTH),
            THEM.targets(BLADE),
            Resolve,
            THEM.pt(BLADE, 4, 3),
        ]),
];

/// `ME` casts `card` with its kicker cost paid.
const fn kicks(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: vellum_card::FaceIx::FRONT,
        costs: Castings::only(0),
    }
}

/// The kicker costs are declared before mana abilities are activated to pay (see
/// [CR 702.33d]): "If a spell's controller declares the intention to pay any of that spell's
/// kicker costs, that spell has been “kicked.”"
///
/// [CR 702.33d]: https://yawgatog.com/resources/magic-rules/#R70233d
const KICKED: &[Scenario] = &[
    Scenario::new("Volshe Tideturner's mana casts a kicked creature spell")
        .interaction(&[PRODIGY])
        .battlefield(P0, &[VOLSHE, FOREST, FOREST, FOREST])
        .hand(P0, &[PRODIGY])
        .library(P0, &[ISLAND; 4])
        .actions(&[
            kicks(PRODIGY),
            ME.tapped(VOLSHE, 1),
            Resolve,
            ME.controls(PRODIGY, 1),
            // Its ability triggers only if it was kicked.
            stack(1),
        ]),
    Scenario::new("Volshe Tideturner's mana doesn't cast a creature spell that isn't kicked")
        .interaction(&[PRODIGY, UNSUMMON])
        .battlefield(P0, &[VOLSHE, FOREST])
        .hand(P0, &[PRODIGY, UNSUMMON])
        // Pass, or cast Unsummon.
        .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
    Scenario::new("Volshe Tideturner's mana casts a spell whose multikicker cost is paid")
        .interaction(&[CHALICE])
        .battlefield(P0, &[VOLSHE, FOREST])
        .hand(P0, &[CHALICE])
        .actions(&[
            ME.casts(CHALICE),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            ME.tapped(VOLSHE, 1),
            Resolve,
            ME.counters(CHALICE, CounterKind::Charge, 1),
        ]),
    // {2}{U}, and {1}{U} for each kick: the Forests don't pay for {U}, so 0 is no answer, and
    // seven mana pays for one kick or two.
    Scenario::new("a creature spell that only Volshe Tideturner's mana can pay for is kicked")
        .interaction(&[ELITE])
        .battlefield(
            P0,
            &[VOLSHE, VOLSHE, VOLSHE, VOLSHE, FOREST, FOREST, FOREST],
        )
        .hand(P0, &[ELITE])
        .actions(&[
            ME.casts(ELITE),
            ME.deciding(DecisionKind::Mode, 2),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
            ME.tapped(VOLSHE, 4),
            Resolve,
            ME.pt(ELITE, 4, 4),
        ]),
    Scenario::new("Volshe Tideturner's mana can't pay for less than one whole kick")
        .interaction(&[ELITE, UNSUMMON])
        .battlefield(P0, &[VOLSHE, VOLSHE, ISLAND, ISLAND])
        .hand(P0, &[ELITE, UNSUMMON])
        // Pass, or cast Unsummon.
        .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
    Scenario::new("Volshe Tideturner's mana casts an instant spell")
        .interaction(&[UNSUMMON])
        .battlefield(P0, &[VOLSHE])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[UNSUMMON])
        .actions(&[
            ME.casts(UNSUMMON),
            ME.targets(BEARS),
            ME.tapped(VOLSHE, 1),
            Resolve,
            THEM.has(Zone::Hand, BEARS, 1),
        ]),
];

/// The scenarios of each card, by its name.
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (LILIANA, PILES),
    (PITLORD, CHOSEN),
    (CUT_DOWN, TOTALS),
    (VOLSHE, KICKED),
];
