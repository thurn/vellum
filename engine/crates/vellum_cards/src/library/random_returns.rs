//! A creature card returned at random from a graveyard with riders on the permanent it becomes:
//! it gains keywords, a delayed triggered ability exiles it at the next end step of the player
//! who returned it, and it is exiled instead if it would leave the battlefield first.

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names::{
    ACT_OF_AGGRESSION, BIRDS_OF_PARADISE, CLOUDSHIFT, CONTAINMENT_PRIEST, GRAFDIGGERS_CAGE,
    GRIZZLY_BEARS, HILL_GIANT, ISLAND, KHERU_LICH_LORD, MOUNTAIN, MURDER, OVINIZE, PLAINS, SHOCK,
    STIFLE, SWAMP, UNSUMMON,
};

const LICH: &str = KHERU_LICH_LORD;
const BEARS: &str = GRIZZLY_BEARS;

/// The end step before the upkeep of the player with the Lich and three Swamps, with cards for
/// both players to draw.
const fn before_upkeep(name: &'static str) -> Scenario {
    Scenario::new(name)
        .at(2, P1, TurnStep::End)
        .battlefield(P0, &[LICH, SWAMP, SWAMP, SWAMP])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
}

/// "At the beginning of your upkeep, you may pay {2}{B}. If you do, return a creature card at
/// random from your graveyard to the battlefield. It gains flying, trample, and haste. Exile that
/// card at the beginning of your next end step. If it would leave the battlefield, exile it
/// instead of putting it anywhere else."
const RETURNED_AT_RANDOM: &[Scenario] = &[
    Scenario::new("one of two creature cards returns, flies over a blocker and is exiled")
        .interaction(&[SHOCK])
        .at(2, P1, TurnStep::End)
        .battlefield(P0, &[LICH, SWAMP, SWAMP, SWAMP])
        .graveyard(P0, &[BEARS, BEARS, SHOCK])
        .library(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[HILL_GIANT])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.yes(),
            ME.tapped(SWAMP, 3),
            ME.controls(BEARS, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Graveyard, SHOCK, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            advance_to(3, TurnStep::End),
            THEM.life(18),
            stack(1),
            Resolve,
            ME.has(Zone::Exile, BEARS, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.controls(LICH, 1),
        ]),
    before_upkeep("a returned creature tramples over a blocker that flies")
        .interaction(&[BIRDS_OF_PARADISE])
        .graveyard(P0, &[HILL_GIANT])
        .battlefield(P1, &[BIRDS_OF_PARADISE])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.yes(),
            advance_to(3, TurnStep::PrecombatMain),
            ME.passes(),
            ME.attacks_with(HILL_GIANT),
            ME.done_attacking(),
            THEM.chooses(DecisionKind::Blocker, BIRDS_OF_PARADISE),
            advance_to(3, TurnStep::End),
            THEM.has(Zone::Graveyard, BIRDS_OF_PARADISE, 1),
            THEM.life(18),
        ]),
    before_upkeep("no creature card returns if the player declines to pay")
        .graveyard(P0, &[BEARS])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.no(),
            ME.tapped(SWAMP, 0),
            ME.has(Zone::Graveyard, BEARS, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::End),
            stack(0),
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
    before_upkeep("no creature card returns if the player can't pay")
        .battlefield(P0, &[LICH, SWAMP, SWAMP])
        .graveyard(P0, &[BEARS])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            stack(0),
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
    before_upkeep("each of two abilities returns a card of its own and exiles it")
        .battlefield(P0, &[LICH, LICH, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .graveyard(P0, &[BEARS, HILL_GIANT])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            stack(2),
            Resolve,
            ME.yes(),
            Resolve,
            ME.yes(),
            ME.controls(BEARS, 1),
            ME.controls(HILL_GIANT, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::PostcombatMain),
            ME.passes(),
            ME.chooses(DecisionKind::TriggerOrder, LICH),
            stack(2),
            Resolve,
            Resolve,
            ME.has(Zone::Exile, BEARS, 1),
            ME.has(Zone::Exile, HILL_GIANT, 1),
            ME.controls(LICH, 2),
        ]),
    // CR 609.3: "If an effect attempts to do something impossible, it does only as much as
    // possible." The payment is made, and nothing is left for the end step to exile.
    before_upkeep("a player with no creature card in their graveyard pays for nothing")
        .interaction(&[SHOCK])
        .graveyard(P0, &[SHOCK])
        .graveyard(P1, &[BEARS])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.yes(),
            ME.tapped(SWAMP, 3),
            ME.has(Zone::Graveyard, SHOCK, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::End),
            stack(0),
            ME.controls(LICH, 1),
        ]),
    // The ruling: "any creature card (including Kheru Lich Lord itself) put into the graveyard in
    // response to that ability may be returned to the battlefield."
    before_upkeep("the creature that has the ability returns if it dies in response")
        .interaction(&[MURDER])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .hand(P1, &[MURDER])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            ME.passes(),
            THEM.casts(MURDER),
            Resolve,
            ME.has(Zone::Graveyard, LICH, 1),
            Resolve,
            ME.yes(),
            ME.controls(LICH, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::End),
            Resolve,
            ME.has(Zone::Exile, LICH, 1),
        ]),
    // The delayed ability finds the permanent whoever controls it, at the end step of the player
    // who controlled the ability that created it.
    before_upkeep("a returned creature that an opponent controls is exiled at the end step")
        .interaction(&[ACT_OF_AGGRESSION])
        .graveyard(P0, &[BEARS])
        .battlefield(P1, &[MOUNTAIN; 5])
        .hand(P1, &[ACT_OF_AGGRESSION])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.yes(),
            THEM.casts(ACT_OF_AGGRESSION),
            THEM.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            THEM.targets(BEARS),
            THEM.controls(BEARS, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::End),
            Resolve,
            THEM.controls(BEARS, 0),
            ME.has(Zone::Exile, BEARS, 1),
        ]),
    // CR 400.7: "An object that moves from one zone to another becomes a new object with no memory
    // of, or relation to, its previous existence." So neither exile applies to it any more.
    before_upkeep("a returned creature that was blinked stays, and dies as any other does")
        .interaction(&[CLOUDSHIFT, SHOCK])
        .battlefield(P0, &[LICH, SWAMP, SWAMP, SWAMP, PLAINS, MOUNTAIN])
        .graveyard(P0, &[BEARS])
        .hand(P0, &[CLOUDSHIFT, SHOCK])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.yes(),
            ME.casts(CLOUDSHIFT),
            ME.targets(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.passes(),
            ME.passes(),
            ME.done_attacking(),
            advance_to(4, TurnStep::Upkeep),
            ME.controls(BEARS, 1),
            THEM.passes(),
            ME.casts(SHOCK),
            ME.targets(BEARS),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Exile, BEARS, 0),
        ]),
    before_upkeep("a returned creature that would go to a hand before the end step is exiled")
        .interaction(&[UNSUMMON])
        .graveyard(P0, &[BEARS])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[UNSUMMON])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.yes(),
            THEM.casts(UNSUMMON),
            THEM.targets(BEARS),
            ME.has(Zone::Hand, BEARS, 0),
            ME.has(Zone::Exile, BEARS, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.passes(),
            ME.done_attacking(),
            advance_to(4, TurnStep::Upkeep),
            ME.has(Zone::Exile, BEARS, 1),
        ]),
    // The ruling: "If the delayed triggered ability is countered, the creature will stay on the
    // battlefield and the ability won't trigger again. However, the replacement effect will still
    // exile the creature when it eventually leaves the battlefield."
    before_upkeep("a returned creature whose delayed exile was countered is exiled as it leaves")
        .interaction(&[STIFLE, UNSUMMON])
        .graveyard(P0, &[BEARS])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[STIFLE, UNSUMMON])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.yes(),
            advance_to(3, TurnStep::PrecombatMain),
            ME.passes(),
            THEM.passes(),
            THEM.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::End),
            ME.passes(),
            THEM.casts(STIFLE),
            Resolve,
            stack(0),
            ME.controls(BEARS, 1),
            advance_to(4, TurnStep::PrecombatMain),
            ME.controls(BEARS, 1),
            THEM.casts(UNSUMMON),
            THEM.targets(BEARS),
            Resolve,
            ME.has(Zone::Hand, BEARS, 0),
            ME.has(Zone::Exile, BEARS, 1),
        ]),
    // The ruling: "If that creature loses all its abilities, it will still be exiled at the
    // beginning of your next end step".
    before_upkeep("a returned creature that lost its abilities is still exiled")
        .interaction(&[OVINIZE])
        .graveyard(P0, &[BEARS])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[OVINIZE])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.yes(),
            THEM.casts(OVINIZE),
            THEM.targets(BEARS),
            ME.pt(BEARS, 0, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::End),
            Resolve,
            ME.has(Zone::Exile, BEARS, 1),
        ]),
    // The card never entered, so no permanent has the riders and nothing exiles the card.
    before_upkeep("a creature card that can't enter from the graveyard stays there")
        .interaction(&[GRAFDIGGERS_CAGE])
        .graveyard(P0, &[BEARS])
        .battlefield(P1, &[GRAFDIGGERS_CAGE])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.yes(),
            ME.has(Zone::Graveyard, BEARS, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::End),
            stack(0),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Exile, BEARS, 0),
        ]),
    before_upkeep("a creature card that is exiled as it would enter stays in exile")
        .interaction(&[CONTAINMENT_PRIEST])
        .graveyard(P0, &[BEARS])
        .battlefield(P1, &[CONTAINMENT_PRIEST])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.yes(),
            ME.controls(BEARS, 0),
            ME.has(Zone::Exile, BEARS, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::End),
            stack(0),
            ME.has(Zone::Exile, BEARS, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(LICH, RETURNED_AT_RANDOM)];
