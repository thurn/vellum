//! "Whenever you activate an ability of [a permanent]", which a mana ability triggers too
//! ([`vellum_card::Act::ActivatesMana`]), on each way that a mana ability is activated: by hand, as
//! a payment, with {T} or not, and with its source sacrificed for it. It triggers once for each
//! activation. See [CR 605.3b]: "An activated mana ability doesn't go on the stack".
//!
//! [CR 605.3b]: https://yawgatog.com/resources/magic-rules/#R6053b

use vellum_card::effect::build::{gain_life, you};
use vellum_card::{Amount, Cost, CostPart, Filter, Players, Term, Trigger};

use super::cast::Game;
use super::events::resolve_all;
use crate::facade::card::{Ability, CardDef, Face, ManaColor, ManaCost, ManaSet, Types};
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Opt, Profile};

const GREEN: ManaSet = ManaSet::one(ManaColor::Green);

const fn permanent(types: Types, abilities: &'static [Ability]) -> Face {
    Face {
        types,
        power: Some(1),
        toughness: Some(1),
        abilities,
        ..Face::EMPTY
    }
}

/// "Whenever you activate an ability of a creature, you gain 10 life."
static LISTENER: CardDef = vellum_card::definition::card(
    "Test Listener",
    &[permanent(
        Types::ENCHANTMENT,
        &[Ability::triggered(&Trigger::activates_any_ability_of(
            Players::You,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&gain_life(you(), 10))],
    )],
);

/// "Whenever you activate an ability of a creature that isn't a mana ability, you gain 100 life."
static DEAF: CardDef = vellum_card::definition::card(
    "Test Deaf Listener",
    &[permanent(
        Types::ENCHANTMENT,
        &[Ability::triggered(&Trigger::activates_ability_of(
            Players::You,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&gain_life(you(), 100))],
    )],
);

static ELF: CardDef = vellum_card::definition::card(
    "Test Elf",
    &[permanent(Types::CREATURE, &[Ability::tap_for_mana(GREEN)])],
);

static ROCK: CardDef = vellum_card::definition::card(
    "Test Rock",
    &[permanent(Types::ARTIFACT, &[Ability::tap_for_mana(GREEN)])],
);

/// "{T}: Add {G} for each creature on the battlefield."
static PRIEST: CardDef = vellum_card::definition::card(
    "Test Priest",
    &[permanent(
        Types::CREATURE,
        &[Ability::mana_of(
            Cost::TAP,
            &[Term::counted(
                ManaColor::Green,
                Amount::Count(&vellum_card::effect::build::permanents(Filter::Types(
                    Types::CREATURE,
                ))),
            )],
        )],
    )],
);

/// "{T}, Sacrifice this creature: Add {G}."
static SERVANT: CardDef = vellum_card::definition::card(
    "Test Servant",
    &[permanent(
        Types::CREATURE,
        &[Ability::mana(
            Cost::of(ManaCost::NONE, &[CostPart::TAP, CostPart::SACRIFICE]),
            GREEN,
        )],
    )],
);

/// "Pay 1 life: Add {G}."
static OGRE: CardDef = vellum_card::definition::card(
    "Test Ogre",
    &[permanent(
        Types::CREATURE,
        &[Ability::mana(Cost::part(&CostPart::Life(1)), GREEN)],
    )],
);

/// "Exhaust — {T}: Add {G}."
static EXHAUSTER: CardDef = vellum_card::definition::card(
    "Test Exhauster",
    &[permanent(
        Types::CREATURE,
        &[Ability::tap_for_mana(GREEN).exhaust()],
    )],
);

/// "{0}: You gain 1 life."
static HEALER: CardDef = vellum_card::definition::card(
    "Test Healer",
    &[permanent(
        Types::CREATURE,
        &[Ability::activated(Cost::NONE).effect(&gain_life(you(), 1))],
    )],
);

/// "You gain 1 life", for {G}.
static SPELL: CardDef = vellum_card::definition::card(
    "Test Spell",
    &[Face::EMPTY
        .cost(ManaCost::new(0, [0, 0, 0, 0, 1, 0]))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LISTENER, &DEAF, &ELF, &ROCK, &PRIEST, &SERVANT, &OGRE, &EXHAUSTER, &HEALER, &SPELL,
]);
const DECK: &Decklist = &[
    (4, "Test Listener"),
    (4, "Test Deaf Listener"),
    (4, "Test Elf"),
    (4, "Test Rock"),
    (4, "Test Priest"),
    (4, "Test Servant"),
    (4, "Test Ogre"),
    (4, "Test Exhauster"),
    (4, "Test Healer"),
    (24, "Test Spell"),
];

fn life(g: &Game, player: Seat) -> i64 {
    vellum_kernel::Number::to_i64(g.s.player(player).life())
}

/// How much life the controller of `listener` gains, after I activate an ability of `source` by
/// hand, or have the payment for a spell do it.
fn gained(source: &str, listener: &str, mine: bool, by_hand: bool) -> i64 {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    if by_hand {
        g.s.set_profile(Profile {
            taps_mana: crate::facade::PlayerSet::only(g.me),
            ..Profile::EXACT
        });
    }
    let who = if mine { g.me } else { g.them };
    g.give(who, listener, Zone::Battlefield);
    let source: Slot = g.give(g.me, source, Zone::Battlefield);
    g.give(g.me, "Test Spell", Zone::Hand);
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let d = g.decide();
    let choice = (0..d.len())
        .map(crate::facade::Choice::at)
        .find(|&c| match d.candidates.option(c) {
            Some(Opt::Mana { slot, .. } | Opt::Activate { slot, .. }) => by_hand && slot == source,
            Some(Opt::Cast { .. }) => !by_hand,
            _ => false,
        })
        .unwrap_or_else(|| panic!("no way to activate, by hand: {by_hand}: {d:?}"));
    g.choose(choice);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.check_invariants(&g.t), Ok(()));
    life(&g, who) - 20
}

#[test]
fn a_mana_ability_triggers_it_once_by_hand_and_as_a_payment() {
    for source in ["Test Elf", "Test Priest", "Test Exhauster"] {
        assert_eq!(
            gained(source, "Test Listener", true, true),
            10,
            "{source} by hand"
        );
        assert_eq!(
            gained(source, "Test Listener", true, false),
            11,
            "{source} for a spell"
        );
    }
}

#[test]
fn a_mana_ability_without_a_tap_symbol_triggers_it() {
    assert_eq!(gained("Test Ogre", "Test Listener", true, true), 9);
    assert_eq!(gained("Test Ogre", "Test Listener", true, false), 10);
}

/// The creature is gone by the time the ability has its mana.
#[test]
fn a_creature_sacrificed_for_its_own_mana_triggers_it() {
    assert_eq!(gained("Test Servant", "Test Listener", true, false), 11);
}

#[test]
fn an_ability_that_uses_the_stack_triggers_it_too() {
    assert_eq!(gained("Test Healer", "Test Listener", true, true), 11);
}

#[test]
fn another_type_of_permanent_and_another_player_do_not() {
    assert_eq!(gained("Test Rock", "Test Listener", true, true), 0);
    assert_eq!(gained("Test Elf", "Test Listener", false, true), 0);
}

#[test]
fn a_trigger_that_leaves_out_mana_abilities_still_does() {
    assert_eq!(gained("Test Elf", "Test Deaf Listener", true, true), 0);
    assert_eq!(gained("Test Elf", "Test Deaf Listener", true, false), 1);
}
