//! Excess damage dealt in combat or by a spell ([`vellum_card::TriggerEvent::DealtExcessDamage`],
//! see CR 120.10), the next permanents to enter as copies of a chosen creature
//! ([`vellum_card::Rewrite::EnterAsCopyOf`]), and half as many counters
//! ([`vellum_card::Rewrite::HalveRoundedDown`]).

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const AEGAR: &str = names::AEGAR_THE_FREEZING_FLAME;
const REFLECTION: &str = names::MYSTIC_REFLECTION;
const VORINCLEX: &str = names::VORINCLEX_MONSTROUS_RAIDER;

/// A 2/2.
const BEARS: &str = names::GRIZZLY_BEARS;
/// A 3/3 Giant.
const GIANT: &str = names::HILL_GIANT;
/// A 3/3 that is neither Giant nor Wizard.
const CENTAUR: &str = names::CENTAUR_COURSER;
/// A 4/4.
const BALOTH: &str = names::RUMBLING_BALOTH;
/// A 2/1 with deathtouch.
const VIPER: &str = names::AMBUSH_VIPER;
/// "When this creature enters, draw a card."
const VISIONARY: &str = names::ELVISH_VISIONARY;
/// A creature with riot.
const WRECKER: &str = names::GHOR_CLAN_WRECKER;
const CLONE: &str = names::CLONE;
const BOLT: &str = names::LIGHTNING_BOLT;
const SHOCK: &str = names::SHOCK;
const ALARM: &str = names::RAISE_THE_ALARM;
const GROWTH: &str = names::BATTLEGROWTH;
const SABLE: &str = names::BRONZE_SABLE;
const SPHERE: &str = names::MIND_STONE;
/// Three loyalty counters.
const WALKER: &str = props::PLANESWALKER.card;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;
const PLUS: CounterKind = CounterKind::PlusOne;

/// P0 casts `spell` at `target`, and it resolves.
const fn burns(spell: &'static str, target: &'static str) -> [Action; 3] {
    [ME.casts(spell), ME.targets(target), Resolve]
}

const BOLTED: [Action; 3] = burns(BOLT, BEARS);
const SHOCKED: [Action; 3] = burns(SHOCK, BEARS);
/// The Bears are the only creature to choose, so nothing is asked.
const CHOSEN: [Action; 2] = [ME.casts(REFLECTION), Resolve];

/// Aegar counts what goes past lethal damage in all, from every source, and asks whether a Giant, a
/// Wizard or a spell of yours did some of the damage this turn.
pub const DEALT_EXCESS: &[Scenario] = &[
    Scenario::new("Aegar draws a card as your spell deals a creature excess damage")
        .interaction(&[BOLT])
        .battlefield(P0, &[AEGAR, MOUNTAIN])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[BOLT])
        .actions(&[
            BOLTED[0],
            BOLTED[1],
            BOLTED[2],
            THEM.has(Zone::Graveyard, BEARS, 1),
            stack(1),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 1),
        ]),
    Scenario::new("Aegar draws nothing for damage that is just lethal")
        .interaction(&[SHOCK])
        .battlefield(P0, &[AEGAR, MOUNTAIN])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[SHOCK])
        .actions(&[
            SHOCKED[0],
            SHOCKED[1],
            SHOCKED[2],
            THEM.has(Zone::Graveyard, BEARS, 1),
            stack(0),
        ]),
    Scenario::new("Aegar draws nothing for your own creature")
        .interaction(&[BOLT])
        .battlefield(P0, &[AEGAR, BEARS, MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            BOLTED[0],
            BOLTED[1],
            BOLTED[2],
            ME.has(Zone::Graveyard, BEARS, 1),
            stack(0),
        ]),
    Scenario::new("Aegar draws a card for the excess of a Giant's combat damage")
        .battlefield(P0, &[AEGAR, GIANT])
        .battlefield(P1, &[BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GIANT),
            ME.done_attacking(),
            Action::choose(P1, DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 1),
        ]),
    Scenario::new("Aegar draws nothing for the excess of another creature's combat damage")
        .battlefield(P0, &[AEGAR, CENTAUR])
        .battlefield(P1, &[BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CENTAUR),
            ME.done_attacking(),
            Action::choose(P1, DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Hand, ISLAND, 0),
        ]),
    // 3 from the Giant and 2 from the Bears: neither is lethal alone, and together they are 1 more.
    Scenario::new("Aegar counts what two blockers together deal once")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[GIANT, BEARS])
        .permanents(P0, &[Permanent::new(AEGAR).tapped()])
        .battlefield(P1, &[BALOTH])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BALOTH),
            ME.chooses(DecisionKind::Blocker, GIANT),
            ME.chooses(DecisionKind::Blocker, BEARS),
            THEM.chooses(DecisionKind::DamageDivision, GIANT),
            advance_to(2, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            stack(0),
            ME.has(Zone::Hand, ISLAND, 1),
        ]),
    // The Shock leaves 2 of the toughness, and 2 damage with deathtouch is 1 more than lethal.
    Scenario::new("Aegar counts all but 1 of a deathtouch attacker's damage as excess")
        .interaction(&[SHOCK])
        .battlefield(P0, &[AEGAR, VIPER, MOUNTAIN])
        .battlefield(P1, &[BALOTH])
        .hand(P0, &[SHOCK])
        .actions(&[
            ME.casts(SHOCK),
            ME.targets(BALOTH),
            Resolve,
            stack(0),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(VIPER),
            ME.done_attacking(),
            Action::choose(P1, DecisionKind::Blocker, BALOTH),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 1),
        ]),
    Scenario::new("Aegar draws a card as a Giant deals a planeswalker excess combat damage")
        .battlefield(P0, &[AEGAR, GIANT])
        .permanents(
            P1,
            &[Permanent::new(WALKER).counters(CounterKind::Loyalty, 2)],
        )
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GIANT),
            ME.chooses(DecisionKind::AttackTarget, WALKER),
            ME.done_attacking(),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 1),
        ]),
    // The Shock leaves 2 of the toughness, and another player's Bolt deals 3.
    Scenario::new("Aegar asks what dealt damage earlier, not what dealt the excess")
        .interaction(&[SHOCK, BOLT])
        .battlefield(P0, &[AEGAR, MOUNTAIN])
        .battlefield(P1, &[BALOTH, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(SHOCK),
            ME.targets(BALOTH),
            Resolve,
            stack(0),
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(BALOTH),
            Resolve,
            THEM.has(Zone::Graveyard, BALOTH, 1),
            ME.has(Zone::Hand, ISLAND, 1),
        ]),
    Scenario::new("Aegar draws nothing for excess damage from another player's spell alone")
        .at(2, P1, TurnStep::PrecombatMain)
        .interaction(&[BOLT])
        .battlefield(P0, &[AEGAR])
        .battlefield(P1, &[BEARS, MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            stack(0),
        ]),
];

/// What enters next is a copy of the chosen creature, whoever controls it and whatever it was, and
/// what enters after that is not.
pub const NEXT_ENTER_AS_COPIES: &[Scenario] = &[
    Scenario::new("Mystic Reflection makes only the next creature a copy")
        .interaction(&[GIANT, CENTAUR])
        .battlefield(
            P0,
            &[
                ISLAND, ISLAND, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, FOREST, FOREST, FOREST,
            ],
        )
        .battlefield(P1, &[BEARS])
        .hand(P0, &[REFLECTION, GIANT, CENTAUR])
        .actions(&[
            CHOSEN[0],
            CHOSEN[1],
            ME.casts(GIANT),
            Resolve,
            ME.controls(BEARS, 1),
            ME.controls(GIANT, 0),
            ME.pt(BEARS, 2, 2),
            ME.casts(CENTAUR),
            Resolve,
            ME.controls(CENTAUR, 1),
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("Mystic Reflection copies the chosen creature as it was before it died")
        .interaction(&[BOLT, GIANT])
        .battlefield(
            P0,
            &[
                ISLAND, ISLAND, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .battlefield(P1, &[BEARS])
        .hand(P0, &[REFLECTION, BOLT, GIANT])
        .actions(&[
            CHOSEN[0],
            CHOSEN[1],
            BOLTED[0],
            BOLTED[1],
            BOLTED[2],
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.casts(GIANT),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("Mystic Reflection makes tokens created together copies")
        .interaction(&[ALARM])
        .battlefield(P0, &[ISLAND, ISLAND, PLAINS, PLAINS])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[REFLECTION, ALARM])
        .actions(&[
            CHOSEN[0],
            CHOSEN[1],
            ME.casts(ALARM),
            Resolve,
            ME.controls(BEARS, 2),
        ]),
    Scenario::new("Mystic Reflection waits while an artifact enters")
        .interaction(&[SPHERE, SABLE])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[REFLECTION, SPHERE, SABLE])
        .actions(&[
            CHOSEN[0],
            CHOSEN[1],
            ME.casts(SPHERE),
            Resolve,
            ME.controls(SPHERE, 1),
            ME.casts(SABLE),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("a creature that enters as a copy has the copied enters ability")
        .interaction(&[VISIONARY, SABLE])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[VISIONARY])
        .hand(P0, &[REFLECTION, SABLE])
        .actions(&[
            ME.casts(REFLECTION),
            Resolve,
            ME.casts(SABLE),
            Resolve,
            ME.controls(VISIONARY, 1),
            stack(1),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 1),
        ]),
    Scenario::new("a planeswalker enters as a copy of a creature with no loyalty counters")
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[REFLECTION, WALKER])
        .actions(&[
            CHOSEN[0],
            CHOSEN[1],
            ME.casts(WALKER),
            Resolve,
            ME.controls(BEARS, 1),
            ME.counters(BEARS, CounterKind::Loyalty, 0),
        ]),
    Scenario::new("Clone enters as a copy of the creature Mystic Reflection chose")
        .interaction(&[CLONE, GIANT])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[BEARS, GIANT])
        .hand(P0, &[REFLECTION, CLONE])
        .actions(&[
            CHOSEN[0],
            ME.targets(BEARS),
            CHOSEN[1],
            ME.casts(CLONE),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("a creature that enters as a copy makes the choice of the copied riot")
        .interaction(&[WRECKER, SABLE])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[WRECKER])
        .hand(P0, &[REFLECTION, SABLE])
        .actions(&[
            ME.casts(REFLECTION),
            Resolve,
            ME.casts(SABLE),
            Resolve,
            ME.yes(),
            ME.controls(WRECKER, 1),
            ME.counters(WRECKER, PLUS, 1),
        ]),
    Scenario::new("another player's creature enters as the copy, too")
        .at(2, P1, TurnStep::PrecombatMain)
        .interaction(&[SABLE])
        .battlefield(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[BEARS, ISLAND, ISLAND])
        .hand(P0, &[REFLECTION])
        .hand(P1, &[SABLE])
        .actions(&[
            THEM.passes(),
            CHOSEN[0],
            THEM.casts(SABLE),
            Resolve,
            THEM.controls(BEARS, 2),
        ]),
];

/// Who puts the counters says whether there are more or fewer.
pub const MORE_AND_FEWER_COUNTERS: &[Scenario] = &[
    Scenario::new("Vorinclex doubles the counters you put on another player's creature")
        .interaction(&[GROWTH])
        .battlefield(P0, &[VORINCLEX, FOREST])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[GROWTH])
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(BEARS),
            Resolve,
            THEM.counters(BEARS, PLUS, 2),
        ]),
    Scenario::new("Vorinclex leaves an opponent no counter of the one they would put")
        .at(2, P1, TurnStep::PrecombatMain)
        .interaction(&[GROWTH])
        .battlefield(P0, &[VORINCLEX])
        .battlefield(P1, &[BEARS, FOREST])
        .hand(P1, &[GROWTH])
        .actions(&[
            THEM.casts(GROWTH),
            THEM.targets(BEARS),
            Resolve,
            THEM.counters(BEARS, PLUS, 0),
        ]),
    Scenario::new("an opponent's planeswalker enters with half its loyalty counters")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[VORINCLEX])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P1, &[WALKER])
        .actions(&[
            THEM.casts(WALKER),
            Resolve,
            THEM.counters(WALKER, CounterKind::Loyalty, 1),
        ]),
    // Doubled first, 1 counter is 2 and then 1. Halved first, it is none.
    Scenario::new("the creature's controller orders their Vorinclex and an opponent's")
        .interaction(&[GROWTH])
        .battlefield(P0, &[VORINCLEX, BEARS, FOREST])
        .battlefield(P1, &[VORINCLEX])
        .hand(P0, &[GROWTH])
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(BEARS),
            Resolve,
            ME.picks(VORINCLEX),
            ME.counters(BEARS, PLUS, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (AEGAR, DEALT_EXCESS),
    (REFLECTION, NEXT_ENTER_AS_COPIES),
    (VORINCLEX, MORE_AND_FEWER_COUNTERS),
];
