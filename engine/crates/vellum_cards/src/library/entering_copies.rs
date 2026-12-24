//! Copies and forms that a permanent has as it enters: token copies attached to what the
//! originals are attached to ([CR 303.4i], [CR 301.5e]), a creature that becomes one of several
//! forms ([CR 707.2]), and an artifact that is a copy of a creature until end of turn
//! ([CR 707.5]).
//!
//! [CR 303.4i]: https://yawgatog.com/resources/magic-rules/#R3034i
//! [CR 301.5e]: https://yawgatog.com/resources/magic-rules/#R3015e
//! [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
//! [CR 707.5]: https://yawgatog.com/resources/magic-rules/#R7075

use vellum_engine::card::Subtype;
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::prelude::Action;
use vellum_scenario::{P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const ARNA: &str = names::ARNA_KENNERUD_SKYCAPTAIN;
const SCIMITAR: &str = props::EQUIPMENT.card;
const STRENGTH: &str = names::HOLY_STRENGTH;
/// A 2/1.
const BEAR: &str = props::VANILLA.card;
const PLUS: CounterKind = CounterKind::PlusOne;

/// The 2/1 with a +1/+1 counter.
const MODIFIED: &[Permanent] = &[Permanent::new(BEAR).counters(PLUS, 1)];

/// P0 controls Arna, Leonin Scimitar and a 2/1 with a +1/+1 counter, and has Holy Strength to
/// cast on it.
const fn arna(name: &'static str) -> Scenario {
    Scenario::new(name)
        .battlefield(P0, &[ARNA, SCIMITAR, names::PLAINS, names::PLAINS])
        .permanents(P0, MODIFIED)
        .hand(P0, &[STRENGTH])
        .interaction(&[STRENGTH])
}

/// The Scimitar is attached to the 2/1, which then attacks.
const EQUIPPED_ATTACK: [Action; 7] = [
    ME.activates(SCIMITAR, 1),
    ME.targets(BEAR),
    Resolve,
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(BEAR),
    ME.done_attacking(),
];

/// Arna Kennerüd, Skycaptain doubles the counters on an attacker, then copies the Equipment and
/// the Aura attached to it, each copy attached to it too.
pub const ATTACHED_COPIES: &[Scenario] = &[
    arna("Arna copies the Equipment and the Aura of an attacker onto it").actions(&[
        ME.casts(STRENGTH),
        ME.targets(BEAR),
        Resolve,
        EQUIPPED_ATTACK[0],
        EQUIPPED_ATTACK[1],
        EQUIPPED_ATTACK[2],
        // 2/1, a counter, the Scimitar's +1/+1 and Holy Strength's +1/+2.
        ME.pt(BEAR, 5, 5),
        EQUIPPED_ATTACK[3],
        EQUIPPED_ATTACK[4],
        EQUIPPED_ATTACK[5],
        EQUIPPED_ATTACK[6],
        Resolve,
        ME.counters(BEAR, PLUS, 2),
        ME.controls(SCIMITAR, 2),
        ME.controls(STRENGTH, 2),
        ME.pt(BEAR, 8, 9),
    ]),
    arna("Arna copies only the nontoken permanents attached to an attacker").actions(&[
        EQUIPPED_ATTACK[0],
        EQUIPPED_ATTACK[1],
        EQUIPPED_ATTACK[2],
        EQUIPPED_ATTACK[3],
        EQUIPPED_ATTACK[4],
        EQUIPPED_ATTACK[5],
        EQUIPPED_ATTACK[6],
        Resolve,
        ME.controls(SCIMITAR, 2),
        advance_to(3, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(BEAR),
        ME.done_attacking(),
        Resolve,
        // The token Scimitar isn't copied: two and one more.
        ME.controls(SCIMITAR, 3),
        ME.counters(BEAR, PLUS, 4),
        ME.pt(BEAR, 9, 8),
    ]),
    arna("Parallel Lives doubles each of the copies Arna creates together")
        .interaction(&[STRENGTH, names::PARALLEL_LIVES])
        .battlefield(
            P0,
            &[
                ARNA,
                SCIMITAR,
                names::PARALLEL_LIVES,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .actions(&[
            ME.casts(STRENGTH),
            ME.targets(BEAR),
            Resolve,
            EQUIPPED_ATTACK[0],
            EQUIPPED_ATTACK[1],
            EQUIPPED_ATTACK[2],
            EQUIPPED_ATTACK[3],
            EQUIPPED_ATTACK[4],
            EQUIPPED_ATTACK[5],
            EQUIPPED_ATTACK[6],
            Resolve,
            ME.controls(SCIMITAR, 3),
            ME.controls(STRENGTH, 3),
            ME.pt(BEAR, 10, 12),
        ]),
];

const SHAPESHIFTER: &str = names::CORRUPTED_SHAPESHIFTER;
const IMAGE: &str = names::PHANTASMAL_IMAGE;

/// P0 has Corrupted Shapeshifter in hand with the Islands to cast it and more.
const fn shapeshifter(name: &'static str) -> Scenario {
    Scenario::new(name)
        .battlefield(P0, &[names::ISLAND; 6])
        .hand(P0, &[SHAPESHIFTER])
}

/// Corrupted Shapeshifter becomes a 3/3 with flying, a 2/5 with vigilance or a 0/12 with defender
/// as it enters.
pub const FORMS: &[Scenario] = &[
    shapeshifter("Corrupted Shapeshifter becomes a 3/3 with flying")
        .battlefield(P1, &[props::GREEN_CREATURE.card])
        .actions(&[
            ME.pt_in(Zone::Hand, SHAPESHIFTER, 0, 0),
            ME.casts(SHAPESHIFTER),
            Resolve,
            ME.deciding(DecisionKind::Mode, 3),
            ME.chooses_form(0),
            ME.pt(SHAPESHIFTER, 3, 3),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SHAPESHIFTER),
            // The green creature can't block it.
            advance_to(3, TurnStep::EndOfCombat),
            THEM.life(17),
        ]),
    shapeshifter("Corrupted Shapeshifter becomes a 2/5 with vigilance").actions(&[
        ME.casts(SHAPESHIFTER),
        Resolve,
        ME.chooses_form(1),
        ME.pt(SHAPESHIFTER, 2, 5),
        advance_to(3, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(SHAPESHIFTER),
        ME.tapped(SHAPESHIFTER, 0),
        advance_to(3, TurnStep::EndOfCombat),
        THEM.life(18),
    ]),
    // Ruling: "if a creature entering the battlefield is copying an 0/12 Corrupted Shapeshifter
    // with defender, you could make it a 3/3 or an 0/12, either way with flying and defender."
    shapeshifter("A copy of a 0/12 Corrupted Shapeshifter chooses a form of its own")
        .interaction(&[IMAGE])
        .hand(P0, &[SHAPESHIFTER, IMAGE])
        .actions(&[
            ME.casts(SHAPESHIFTER),
            Resolve,
            ME.chooses_form(2),
            ME.pt(SHAPESHIFTER, 0, 12),
            ME.casts(IMAGE),
            Resolve,
            ME.picks_up_to(SHAPESHIFTER),
            ME.deciding(DecisionKind::Mode, 3),
            ME.chooses_form(0),
            ME.controls(SHAPESHIFTER, 2),
            // Neither can attack: the Image has the 0/12's defender beside its own flying.
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.life(20),
            advance_to(3, TurnStep::End),
            THEM.life(20),
        ]),
    // A permanent that becomes a copy doesn't enter, so it has the form its controller chose.
    Scenario::new("A creature that becomes a copy of Corrupted Shapeshifter has its form")
        .interaction(&[names::SHAPESHARER])
        .battlefield(
            P0,
            &[
                names::SHAPESHARER,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[SHAPESHIFTER])
        .actions(&[
            ME.casts(SHAPESHIFTER),
            Resolve,
            ME.chooses_form(1),
            ME.activates(names::SHAPESHARER, 0),
            ME.targets(names::SHAPESHARER),
            ME.targets(SHAPESHIFTER),
            Resolve,
            ME.controls(SHAPESHIFTER, 2),
            ME.pt(SHAPESHIFTER, 2, 5),
        ]),
];

const MIRROR: &str = names::CURSED_MIRROR;

/// P0 has Cursed Mirror in hand with the Mountains to cast it.
const fn mirror(name: &'static str) -> Scenario {
    Scenario::new(name)
        .battlefield(P0, &[names::MOUNTAIN; 3])
        .hand(P0, &[MIRROR])
}

/// Cursed Mirror enters as a copy of a creature with haste, and is itself again at end of turn.
pub const COPY_UNTIL_END_OF_TURN: &[Scenario] = &[
    mirror("Cursed Mirror attacks as a copy of a creature and is an artifact again after the turn")
        .battlefield(P1, &[props::FLIER.card])
        .actions(&[
            ME.casts(MIRROR),
            Resolve,
            ME.picks_up_to(props::FLIER.card),
            ME.controls(props::FLIER.card, 1),
            ME.controls(MIRROR, 0),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(props::FLIER.card),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(17),
            advance_to(2, TurnStep::Upkeep),
            ME.controls(props::FLIER.card, 0),
            ME.controls(MIRROR, 1),
            ME.creature(MIRROR, false),
        ]),
    mirror("Cursed Mirror may enter as itself")
        .battlefield(P1, &[props::FLIER.card])
        .actions(&[
            ME.casts(MIRROR),
            Resolve,
            ME.done_picking(),
            ME.controls(MIRROR, 1),
            ME.creature(MIRROR, false),
        ]),
    // Ruling: "Any enters-the-battlefield abilities of the copied creature will trigger when
    // Cursed Mirror enters the battlefield."
    mirror("The copied creature's enters ability triggers for Cursed Mirror")
        .interaction(&[names::BEZA_THE_BOUNDING_SPRING])
        .life(P0, 10)
        .battlefield(P1, &[names::BEZA_THE_BOUNDING_SPRING])
        .actions(&[
            ME.casts(MIRROR),
            Resolve,
            ME.picks_up_to(names::BEZA_THE_BOUNDING_SPRING),
            Resolve,
            ME.life(14),
            ME.pt(names::BEZA_THE_BOUNDING_SPRING, 4, 5),
            ME.has_subtype(names::BEZA_THE_BOUNDING_SPRING, Subtype::Elk, true),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ARNA, ATTACHED_COPIES),
    (SHAPESHIFTER, FORMS),
    (MIRROR, COPY_UNTIL_END_OF_TURN),
];
