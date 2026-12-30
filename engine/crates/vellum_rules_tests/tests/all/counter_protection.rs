use vellum_card::effect::build::{
    change_rule, counter, draw, gain_life, permanents, sequence, target, you,
};
use vellum_card::phrases::power_is;
use vellum_card::prelude::power_at_least;
use vellum_card::{
    Ability, Amount, CardDef, CastingOption, Colors, Cost, Duration, Face, FaceIx, Filter,
    Governed, Keywords, LayerSpec, ManaCost, Modification, Objects, Players, RuleChange,
    TargetSpec, TurnStep, Types, When, Zone,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::Slot;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile, turn};

const fn protection(filter: Filter) -> RuleChange {
    RuleChange {
        players: Players::You,
        what: Governed::Counter(Objects::All {
            zone: Zone::Stack,
            filter,
        }),
        when: When::Never,
    }
}

const fn card(name: &'static str, face: &'static Face) -> CardDef {
    CardDef {
        name,
        shape: vellum_card::definition::Shape::Single,
        faces: std::slice::from_ref(face),
        tokens: &[],
    }
}

static GUARD: CardDef = card(
    "Test Counter Guard",
    &Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&protection(Filter::Colors(
            Colors::GREEN,
        )))],
        has_mana_cost: true,
        ..Face::EMPTY
    },
);

static TURN_GUARD: CardDef = card(
    "Test Turn Guard",
    &Face {
        cost: ManaCost::new(1, [0; 6]),
        types: Types::INSTANT,
        abilities: &[
            Ability::spell().effect(&change_rule(&protection(Filter::Any), Duration::EndOfTurn))
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    },
);

const GREEN_FACE: Face = Face {
    cost: ManaCost::new(1, [0; 6]),
    types: Types::INSTANT,
    colors: Colors::GREEN,
    abilities: &[Ability::spell().effect(&gain_life(you(), 1))],
    has_mana_cost: true,
    ..Face::EMPTY
};

static GREEN_SPELL: CardDef = card("Test Green Spell", &GREEN_FACE);

static BLUE_SPELL: CardDef = card(
    "Test Blue Spell",
    &Face {
        colors: Colors::BLUE,
        ..GREEN_FACE
    },
);

static DEVOID_SPELL: CardDef = card(
    "Test Devoid Spell",
    &Face {
        keywords: Keywords::DEVOID,
        ..GREEN_FACE
    },
);

static COUNTER: CardDef = card(
    "Test Counter and Draw",
    &Face {
        cost: ManaCost::new(1, [0; 6]),
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&sequence(&[counter(target()), draw(you(), 1)]))],
        has_mana_cost: true,
        ..Face::EMPTY
    },
);

/// "Creature spells you control with power 5 or greater can't be countered."
static STRONG_GUARD: CardDef = card(
    "Test Strong Guard",
    &Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&protection(Filter::All(&[
            Filter::Types(Types::CREATURE),
            power_at_least(5),
        ])))],
        has_mana_cost: true,
        ..Face::EMPTY
    },
);

const fn creature(power: i8) -> Face {
    Face {
        cost: ManaCost::new(1, [0; 6]),
        types: Types::CREATURE,
        power: Some(power),
        toughness: Some(5),
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

static STRONG: CardDef = card("Test Strong", &creature(5));
static WEAK: CardDef = card("Test Weak", &creature(4));

/// "This creature's power is equal to the number of lands you control."
static COUNTS_LANDS: CardDef = card(
    "Test Counts Lands",
    &creature(0).abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[power_is(&Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ]))))],
    })]),
);

/// A 5/5 with morph, whose spell is a 2/2 while it is face down (see CR 708.4).
static MORPH: CardDef = card(
    "Test Strong Morph",
    &Face {
        casting: &[CastingOption::Morph(Cost::mana(ManaCost::generic(1)))],
        ..creature(5)
    },
);

/// A 5/5 for {X}.
static VARIABLE: CardDef = card(
    "Test Strong X",
    &Face {
        cost: ManaCost {
            x: 1,
            ..ManaCost::generic(0)
        },
        ..creature(5)
    },
);

/// "Creatures you control get +1/+1."
static ANTHEM: CardDef = card(
    "Test Anthem",
    &Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    },
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &GUARD,
    &TURN_GUARD,
    &GREEN_SPELL,
    &BLUE_SPELL,
    &DEVOID_SPELL,
    &COUNTER,
]);

const DECK: &Decklist = &[
    (20, LAND.name),
    (2, GUARD.name),
    (2, TURN_GUARD.name),
    (2, GREEN_SPELL.name),
    (2, BLUE_SPELL.name),
    (2, DEVOID_SPELL.name),
    (2, COUNTER.name),
];

static POWER_CARDS: CardTable = CardTable::new(&[
    &LAND,
    &STRONG_GUARD,
    &STRONG,
    &WEAK,
    &COUNTS_LANDS,
    &MORPH,
    &VARIABLE,
    &ANTHEM,
    &GREEN_SPELL,
    &COUNTER,
]);

const POWER_DECK: &Decklist = &[
    (20, LAND.name),
    (1, STRONG_GUARD.name),
    (1, STRONG.name),
    (1, WEAK.name),
    (1, COUNTS_LANDS.name),
    (1, MORPH.name),
    (1, VARIABLE.name),
    (1, ANTHEM.name),
    (1, GREEN_SPELL.name),
    (1, COUNTER.name),
];

fn game() -> Game {
    game_of(&CARDS, DECK)
}

/// A game with the creatures of the rule about power.
fn power_game() -> Game {
    game_of(&POWER_CARDS, POWER_DECK)
}

fn game_of(cards: &'static CardTable, deck: &Decklist) -> Game {
    let mut g = Game::with(cards, deck, Profile::EXACT);
    for player in [g.me, g.them] {
        for _ in 0..3 {
            g.give(player, LAND.name, Zone::Battlefield);
        }
    }
    g
}

fn attempt_counter(g: &mut Game, name: &str) -> Slot {
    let spell = g.give(g.me, name, Zone::Hand);
    counter_cast(g, spell, cast(spell))
}

/// Has the starting player cast `spell` as `opt` says, and the other player aim a counterspell at
/// it.
fn counter_cast(g: &mut Game, spell: Slot, opt: Opt) -> Slot {
    let counter = g.give(g.them, COUNTER.name, Zone::Hand);
    g.pick(opt);
    if g.current().kind != DecisionKind::Priority {
        g.pick(Opt::Number(1));
    }
    g.pick(cast(counter));
    if g.current().kind == DecisionKind::Target {
        g.pick_object(spell);
    }
    assert_eq!(g.s.stack().len(), 2);
    spell
}

#[test]
fn a_static_rule_protects_only_matching_spells_and_the_counterspell_still_draws() {
    for (name, expected) in [
        (GREEN_SPELL.name, Zone::Stack),
        (BLUE_SPELL.name, Zone::Graveyard),
        (DEVOID_SPELL.name, Zone::Graveyard),
    ] {
        let mut g = game();
        g.give(g.me, GUARD.name, Zone::Battlefield);
        let drawn = g.on_top(g.them, LAND.name);
        let spell = attempt_counter(&mut g, name);
        g.pass_both();
        assert_eq!(g.s.object(spell).zone(), expected);
        assert_eq!(g.s.object(drawn).zone(), Zone::Hand);
    }
}

#[test]
fn a_static_rule_stops_protecting_spells_when_its_source_leaves() {
    let mut g = game();
    let source = g.give(g.me, GUARD.name, Zone::Battlefield);
    let spell = attempt_counter(&mut g, GREEN_SPELL.name);
    g.s.move_object(
        &mut crate::facade::replacement::event::Sink::off(),
        source,
        Zone::Graveyard,
        crate::facade::zone::Place::Top,
    )
    .unwrap();
    g.pass_both();
    assert_eq!(g.s.object(spell).zone(), Zone::Graveyard);
}

#[test]
fn a_resolved_rule_protects_spells_until_cleanup() {
    let mut g = game();
    let guard = g.give(g.me, TURN_GUARD.name, Zone::Hand);
    g.pick(cast(guard));
    g.pass_both();

    let spell = attempt_counter(&mut g, BLUE_SPELL.name);
    g.pass_both();
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    g.pass_both();

    g.at(g.me, TurnStep::End);
    turn::end_step(&mut g.s, &g.t, &mut g.x.events).unwrap();
    turn::begin_turn(&mut g.s, &g.t, &mut g.x.events).unwrap();
    g.at(g.me, TurnStep::Upkeep);

    let spell = attempt_counter(&mut g, GREEN_SPELL.name);
    g.pass_both();
    assert_eq!(g.s.object(spell).zone(), Zone::Graveyard);
}

#[test]
fn a_rule_about_power_reads_each_creature_spell_as_it_is_on_the_stack() {
    for (name, lands, expected) in [
        (STRONG.name, 0, Zone::Stack),
        (WEAK.name, 0, Zone::Graveyard),
        (VARIABLE.name, 0, Zone::Stack),
        // An ability that defines its power works on the stack too (see CR 604.3).
        (COUNTS_LANDS.name, 1, Zone::Graveyard),
        (COUNTS_LANDS.name, 2, Zone::Stack),
        // No creature spell.
        (GREEN_SPELL.name, 0, Zone::Graveyard),
    ] {
        let mut g = power_game();
        g.give(g.me, STRONG_GUARD.name, Zone::Battlefield);
        // A bonus to creatures is one to permanents, never to a spell (see CR 109.2).
        g.give(g.me, ANTHEM.name, Zone::Battlefield);
        for _ in 0..lands {
            g.give(g.me, LAND.name, Zone::Battlefield);
        }
        let spell = attempt_counter(&mut g, name);
        g.pass_both();
        assert_eq!(g.s.object(spell).zone(), expected, "{name}, {lands}");
    }
}

#[test]
fn a_face_down_creature_spell_has_power_two_whatever_its_card_says() {
    let mut g = power_game();
    g.give(g.me, STRONG_GUARD.name, Zone::Battlefield);
    let spell = g.give(g.me, MORPH.name, Zone::Hand);
    let d = g.current();
    let face_down = (0..d.len() as u16)
        .filter_map(|i| d.candidates.option(Choice(i)))
        .find(|opt| {
            matches!(opt, Opt::Cast { slot, how } if *slot == spell && how.face() == FaceIx::DOWN)
        })
        .expect("three lands pay for a face-down spell");
    let spell = counter_cast(&mut g, spell, face_down);
    g.pass_both();
    assert_eq!(g.s.object(spell).zone(), Zone::Graveyard);
}

#[test]
fn a_rule_about_power_protects_its_controllers_spells_while_it_is_there() {
    // An opponent's permanent does nothing for your spell.
    let mut g = power_game();
    g.give(g.them, STRONG_GUARD.name, Zone::Battlefield);
    let spell = attempt_counter(&mut g, STRONG.name);
    g.pass_both();
    assert_eq!(g.s.object(spell).zone(), Zone::Graveyard);
    // Nor does one that left while the spell waited.
    let mut g = power_game();
    let source = g.give(g.me, STRONG_GUARD.name, Zone::Battlefield);
    let spell = attempt_counter(&mut g, STRONG.name);
    g.s.move_object(
        &mut crate::facade::replacement::event::Sink::off(),
        source,
        Zone::Graveyard,
        crate::facade::zone::Place::Top,
    )
    .unwrap();
    g.pass_both();
    assert_eq!(g.s.object(spell).zone(), Zone::Graveyard);
}
