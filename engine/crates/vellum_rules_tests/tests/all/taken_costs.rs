//! Costs that count or remember what they took, with test-only cards: exert as a cost of an
//! ability, the permanent a spell's additional cost sacrificed, any number of permanents
//! sacrificed, and a search that reads what was sacrificed.

use vellum_card::ObjectAbility;
use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast, object_index};
use crate::facade::ids::Slot;
use crate::facade::state::ObjectMarks;
use crate::facade::table::Capability;
use crate::facade::{CardTable, Choice, Decision, DecisionKind, Decklist, Opt, Profile};

/// "Exert this artifact: You gain 1 life.", with no {T}.
static EXERTER: CardDef = card(
    "Test Exerter",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::part(&CostPart::EXERT)).effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

const SACRIFICE_A_CREATURE: CostPart = CostPart::sacrifice(Filter::Types(Types::CREATURE));

/// "As an additional cost to cast this spell, sacrifice a creature. You gain 1 life. If the
/// sacrificed creature was an artifact, you gain 10 life."
static RITE: CardDef = card(
    "Test Rite",
    &[Face {
        types: Types::INSTANT,
        additional_cost: &[SACRIFICE_A_CREATURE],
        abilities: &[Ability::spell().effect(&sequence(&[
            gain_life(you(), 1),
            if_then(
                Condition::Is(
                    Objects::Paid(CostAction::Sacrifice),
                    Filter::Types(Types::ARTIFACT),
                ),
                &gain_life(you(), 10),
            ),
        ]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Copy target spell."
static ECHO: CardDef = card(
    "Test Echo",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&copy_spell(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Sacrifice a creature: Search your library for a creature card with mana value less than or
/// equal to the sacrificed creature's mana value, put it onto the battlefield, then shuffle."
static SEEKER: CardDef = card(
    "Test Seeker",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::part(&SACRIFICE_A_CREATURE)).effect(&search(
                you(),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::stat(
                        Stat::ManaValue,
                        Comparison::AtMost,
                        StatValue::Amount(&Amount::ManaValue(Objects::Paid(CostAction::Sacrifice))),
                    ),
                ]),
                Found::OntoBattlefield,
            )),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Sacrifice two or more creatures: You gain 1 life for each creature sacrificed this way."
static PYRE: CardDef = card(
    "Test Pyre",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::part(&CostPart::sacrifice_at_least(
            Filter::Types(Types::CREATURE),
            2,
        )))
        .effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::Count(&Objects::Paid(CostAction::Sacrifice)),
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Sacrifice a creature, Return this permanent to its owner's hand: You gain 1 life", on a
/// permanent that is a creature itself.
static REVENANT: CardDef = card(
    "Test Revenant",
    &[Face {
        abilities: &[Ability::activated(Cost::of_parts(&[
            SACRIFICE_A_CREATURE,
            CostPart::RETURN_THIS,
        ]))
        .effect(&gain_life(you(), 1))],
        ..body(Types::CREATURE.union(Types::ENCHANTMENT), 2)
    }],
);

/// A creature of `types` with this generic mana cost.
const fn body(types: Types, generic: u8) -> Face {
    Face {
        types,
        cost: ManaCost::generic(generic),
        power: Some(1),
        toughness: Some(1),
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

static TWO: CardDef = card("Test Two", &[body(Types::CREATURE, 2)]);
static THREE: CardDef = card("Test Three", &[body(Types::CREATURE, 3)]);
static ROBOT: CardDef = card(
    "Test Robot",
    &[body(Types::CREATURE.union(Types::ARTIFACT), 1)],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &EXERTER, &RITE, &ECHO, &SEEKER, &PYRE, &TWO, &THREE, &ROBOT, &REVENANT,
]);
const DECK: &Decklist = &[
    (20, "Test Land"),
    (2, "Test Exerter"),
    (2, "Test Rite"),
    (2, "Test Echo"),
    (2, "Test Seeker"),
    (2, "Test Pyre"),
    (4, "Test Two"),
    (2, "Test Three"),
    (2, "Test Robot"),
    (2, "Test Revenant"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// The objects among the options of a decision that may also end.
fn objects(d: &Decision) -> impl Iterator<Item = Slot> + '_ {
    d.candidates.options().filter_map(|option| match option {
        Opt::Object(slot) => Some(slot),
        _ => None,
    })
}

fn activate(g: &mut Game, slot: Slot) {
    g.pick(Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    });
}

/// Passes to the precombat main phase of the next turn.
fn next_turn(g: &mut Game) {
    let turn = g.s.turn().number();
    loop {
        let d = g.decide();
        if g.s.turn().number() > turn && g.s.turn().step() == TurnStep::PrecombatMain {
            return;
        }
        match d.kind {
            DecisionKind::Priority => g.pick(Opt::Pass),
            DecisionKind::Attacker | DecisionKind::Blocker => g.pick(Opt::Done),
            _ => g.choose(Choice(0)),
        }
    }
}

/// See CR 701.43b: a permanent can be exerted though it isn't tapped, and again though it has
/// already been exerted, and both effects expire in the same untap step.
#[test]
fn a_permanent_exerted_twice_as_a_cost_skips_one_untap_step() {
    let mut g = game();
    let me = g.me;
    assert!(g.t.can(Capability::SkipsUntap) && !g.t.can(Capability::AttackChoices));
    let exerter = g.give(me, EXERTER.name, Zone::Battlefield);
    for life in [21, 22] {
        activate(&mut g, exerter);
        g.pass_both();
        assert_eq!(g.s.player(me).life(), life);
        assert_eq!(g.s.marks(exerter).exerter(), Some(me));
        assert!(!g.s.object(exerter).is_tapped());
    }
    g.s.board().set_tapped(exerter, true);
    next_turn(&mut g);
    assert!(g.s.marks(exerter).contains(ObjectMarks::EXERTED));
    next_turn(&mut g);
    assert!(g.s.object(exerter).is_tapped());
    assert!(!g.s.marks(exerter).contains(ObjectMarks::EXERTED));
    next_turn(&mut g);
    next_turn(&mut g);
    assert!(!g.s.object(exerter).is_tapped());
}

/// Casts the Rite with `body` sacrificed, copies it if `copied`, and resolves everything.
fn life_after_rite(body: &str, copied: bool) -> i16 {
    let mut g = game();
    let me = g.me;
    let offered = g.give(me, body, Zone::Battlefield);
    // A second creature, so that what to sacrifice is asked.
    g.give(me, THREE.name, Zone::Battlefield);
    let rite = g.give(me, RITE.name, Zone::Hand);
    let echo = g.give(me, ECHO.name, Zone::Hand);
    g.pick(cast(rite));
    g.pick_object(offered);
    assert_eq!(g.s.object(offered).zone(), Zone::Graveyard);
    if copied {
        g.pick(cast(echo));
        let d = g.current();
        if d.kind == DecisionKind::Target {
            g.choose(object_index(&d, rite).expect("the Rite is a target"));
        }
        g.pass_both();
    }
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
    g.s.player(me).life()
}

#[test]
fn a_spell_reads_the_types_of_what_it_sacrificed() {
    assert_eq!(life_after_rite(TWO.name, false), 21);
    assert_eq!(life_after_rite(ROBOT.name, false), 31);
}

/// See CR 707.10: a copy of a spell copies the decisions made for it, what its cost took among
/// them.
#[test]
fn a_copy_of_the_spell_reads_what_the_original_sacrificed() {
    assert_eq!(life_after_rite(TWO.name, true), 22);
    assert_eq!(life_after_rite(ROBOT.name, true), 42);
}

/// A bound of an amount in a search's filter is that amount, not the X of the ability, which
/// has none.
#[test]
fn a_search_reads_an_amount_as_its_bound() {
    let mut g = game();
    let me = g.me;
    let seeker = g.give(me, SEEKER.name, Zone::Battlefield);
    g.give(me, TWO.name, Zone::Battlefield);
    // On top of the library, so that none of them is in the opening hand.
    for name in [TWO.name, THREE.name, ROBOT.name] {
        g.on_top(me, name);
    }
    activate(&mut g, seeker);
    g.pass_both();
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::ChooseUpTo);
    let names: Vec<_> = objects(&d)
        .map(|slot| g.s.definition_name(&g.t, slot))
        .collect();
    assert!(names.contains(&TWO.name) && names.contains(&ROBOT.name));
    assert!(!names.contains(&THREE.name));
}

#[test]
fn a_cost_of_two_or_more_ends_only_after_two_and_counts_what_it_took() {
    let mut g = game();
    let me = g.me;
    let pyre = g.give(me, PYRE.name, Zone::Battlefield);
    let two = g.give(me, TWO.name, Zone::Battlefield);
    activatable(&mut g, pyre, false);
    let three = g.give(me, THREE.name, Zone::Battlefield);
    let robot = g.give(me, ROBOT.name, Zone::Battlefield);
    activatable(&mut g, pyre, true);
    activate(&mut g, pyre);
    assert_eq!(g.current().kind, DecisionKind::ChooseObject);
    g.pick_object(two);
    assert_eq!(g.current().kind, DecisionKind::ChooseObject);
    g.pick_object(three);
    // Nothing has moved yet: all of them are sacrificed together.
    assert_eq!(g.s.object(two).zone(), Zone::Battlefield);
    assert_eq!(g.current().kind, DecisionKind::ChooseUpTo);
    g.pick(Opt::Done);
    assert_eq!(g.s.object(two).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(three).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(robot).zone(), Zone::Battlefield);
    g.pass_both();
    assert_eq!(g.s.player(me).life(), 22);
}

/// Asserts whether the ability of the permanent in `slot` is offered.
fn activatable(g: &mut Game, slot: Slot, offered: bool) {
    let ability = ObjectAbility::own(0);
    let found = super::cast::index_of(&g.current(), Opt::Activate { slot, ability });
    assert_eq!(found.is_some(), offered);
}

/// Interchangeable creatures are offered as one, and the prompt still says how many of them can
/// be sacrificed. The first two of four are the only way to pay, so they are picked unasked.
#[test]
fn a_cost_of_any_number_counts_each_of_several_alike() {
    let mut g = game();
    let me = g.me;
    let pyre = g.give(me, PYRE.name, Zone::Battlefield);
    for _ in 0..4 {
        g.give(me, TWO.name, Zone::Battlefield);
    }
    activate(&mut g, pyre);
    for most in [2, 1] {
        let d = g.current();
        assert_eq!(d.prompt.most, most);
        let next = objects(&d).next().expect("another creature to sacrifice");
        g.pick(Opt::Object(next));
    }
    g.pass_both();
    assert_eq!(g.s.player(me).life(), 24);
}

/// A permanent that its own cost returns to a hand can't also be the creature that cost sacrifices
/// (see CR 118.3), so alone it can't be activated, and beside another creature only the other one
/// is sacrificed.
#[test]
fn a_permanent_returned_by_its_cost_is_not_the_creature_sacrificed() {
    let offers = |g: &mut Game, revenant| {
        let wanted = Opt::Activate {
            slot: revenant,
            ability: ObjectAbility::own(0),
        };
        let d = g.decide();
        d.candidates.options().any(|option| option == wanted)
    };
    let mut alone = game();
    let revenant = alone.give(alone.me, REVENANT.name, Zone::Battlefield);
    assert!(!offers(&mut alone, revenant));

    let mut g = game();
    let revenant = g.give(g.me, REVENANT.name, Zone::Battlefield);
    let two = g.give(g.me, TWO.name, Zone::Battlefield);
    let three = g.give(g.me, THREE.name, Zone::Battlefield);
    assert!(offers(&mut g, revenant));
    activate(&mut g, revenant);
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::ChooseObject, "{d:?}");
    assert!(object_index(&d, two).is_some() && object_index(&d, three).is_some());
    assert!(object_index(&d, revenant).is_none());
    g.pick_object(two);
    assert_eq!(g.s.object(two).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(revenant).zone(), Zone::Hand);
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 21);
}
