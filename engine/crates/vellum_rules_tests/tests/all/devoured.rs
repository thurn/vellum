//! What a permanent's abilities read of the creatures it devoured, with test-only cards: "if it
//! devoured a creature" as a static ability and "the number of Goblins it devoured".
//!
//! Implements: none. Exercises CR 702.82b.

use vellum_card::effect::build::{exile, onto_battlefield_under, put_onto_battlefield, those, you};
use vellum_card::prelude::*;
use vellum_card::{Comparison, LayerSpec, Modification, Replacement};

use super::LAND;
use super::cast::{Game, cast};
use super::stacks::{large_game_of, put_token_stack_on_battlefield, refresh_and_decide};
use crate::facade::card::Purpose;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, Opt, Profile, Replay, Scratch, Slot, apply,
};

const fn creature(subtypes: Subtypes) -> Face {
    Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .subtypes(subtypes)
        .power_toughness(1, 1)
}

static BEAR: CardDef = card("Test Bear", &[creature(Subtypes::of(&[Subtype::Bear]))]);
static GOBLIN: CardDef = card("Test Goblin", &[creature(Subtypes::of(&[Subtype::Goblin]))]);
static CHANGELING: CardDef = card(
    "Test Changeling",
    &[creature(Subtypes::every(Types::CREATURE)).keywords(Keywords::CHANGELING)],
);

/// A 1/1 with devour 1 and "This creature has flying and trample if it devoured a creature."
static HATCHLING: CardDef = card(
    "Test Hatchling",
    &[creature(Subtypes::of(&[])).abilities(&[
        Ability::devour(1),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Devoured(Objects::This),
                Comparison::AtLeast,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::AddKeywords(
                Keywords::FLYING.union(Keywords::TRAMPLE),
            )],
        }),
    ])],
);

static GAIN_TWICE_GOBLINS: Effect = Effect::GainLife {
    player: Players::You,
    amount: Amount::Times(
        2,
        &Amount::DevouredMatching(Objects::This, &Filter::Subtype(Subtype::Goblin)),
    ),
};

/// A 1/1 with devour 1 and "When this creature enters, you gain life equal to twice the number of
/// Goblins it devoured."
static GOBLIN_EATER: CardDef = card(
    "Test Goblin Eater",
    &[creature(Subtypes::of(&[]))
        .abilities(&[Ability::devour(1), when_enters(&GAIN_TWICE_GOBLINS)])],
);

static CREATURE: Filter = Filter::Types(Types::CREATURE);

/// A 0/0 with "Devour X, where X is the number of creatures devoured this way" and "When this
/// creature enters, you gain life equal to the number of creatures it devoured."
static HELLION: CardDef = card(
    "Test Hellion",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(0, 0)
        .abilities(&[
            Ability::replacing(&Replacement::devour_that_many(&CREATURE)),
            when_enters(&Effect::GainLife {
                player: Players::You,
                amount: Amount::Devoured(Objects::This),
            }),
        ])],
);

/// "You may have this creature enter as a copy of any creature on the battlefield."
static CLONE: CardDef =
    card(
        "Test Clone",
        &[creature(Subtypes::of(&[])).abilities(&[Ability::replacing(
            &Replacement::enter_as_copy(&Filter::Types(Types::CREATURE), None),
        )])],
    );

const fn instant(abilities: &'static [Ability]) -> Face {
    Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(abilities)
}

/// "Exile target creature, then return it to the battlefield under your control."
static BLINK: CardDef = card(
    "Test Blink",
    &[instant(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            exile(target()),
            put_onto_battlefield(&onto_battlefield_under(those(), you())),
        ]))])],
);
static DESTROY: CardDef = card(
    "Test Destroy",
    &[instant(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy(target()))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &BEAR,
    &GOBLIN,
    &CHANGELING,
    &HATCHLING,
    &GOBLIN_EATER,
    &HELLION,
    &CLONE,
    &BLINK,
    &DESTROY,
]);
const DECK: &Decklist = &[
    (20, "Test Land"),
    (4, "Test Bear"),
    (4, "Test Goblin"),
    (4, "Test Changeling"),
    (2, "Test Hatchling"),
    (2, "Test Goblin Eater"),
    (2, "Test Hellion"),
    (2, "Test Clone"),
    (1, "Test Blink"),
    (1, "Test Destroy"),
];

/// A game with `names` on my battlefield.
fn with(names: &[&str]) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for name in names {
        g.give(g.me, name, Zone::Battlefield);
    }
    g
}

/// Casts the card named `name`, at `target` if it has one, and passes until it resolves or asks.
fn play(g: &mut Game, name: &str, target: Option<Slot>) -> Slot {
    let slot = g.give(g.me, name, Zone::Hand);
    g.pick(cast(slot));
    if let Some(target) = target
        && g.current().kind != DecisionKind::Priority
    {
        g.pick_object(target);
    }
    g.pass_both();
    slot
}

/// The creatures on my battlefield named `name`.
fn named(g: &Game, name: &str) -> Vec<Slot> {
    (g.s.battlefield().iter().copied())
        .filter(|&slot| g.s.definition_name(&g.t, slot) == name)
        .collect()
}

/// Answers devour's question with one creature of each name, and then no more.
fn devour(g: &mut Game, names: &[&str]) {
    for name in names {
        let d = g.current();
        assert_eq!(d.kind, DecisionKind::ChooseUpTo, "{d:?}");
        let food = (named(g, name).into_iter())
            .find(|&slot| super::cast::index_of(&d, Opt::Object(slot)).is_some())
            .unwrap_or_else(|| panic!("no {name} offered in {d:?}"));
        g.pick(Opt::Object(food));
    }
    if g.current().kind == DecisionKind::ChooseUpTo {
        g.pick(Opt::Done);
    }
}

fn life(g: &Game) -> i64 {
    g.s.player(g.me).life().into()
}

fn flies_and_tramples(g: &mut Game, slot: Slot) -> bool {
    g.current();
    let both = Keywords::FLYING.union(Keywords::TRAMPLE);
    g.s.keywords(&g.t, slot).contains(both)
}

#[test]
fn a_static_ability_works_only_if_its_creature_devoured_one() {
    let mut g = with(&["Test Bear", "Test Bear"]);
    let hungry = play(&mut g, "Test Hatchling", None);
    devour(&mut g, &[]);
    assert!(!flies_and_tramples(&mut g, hungry));
    let fed = play(&mut g, "Test Hatchling", None);
    devour(&mut g, &["Test Bear"]);
    assert!(flies_and_tramples(&mut g, fed));
    assert!(!flies_and_tramples(&mut g, hungry), "each reads its own");
}

#[test]
fn a_blinked_creature_forgets_what_it_devoured() {
    let mut g = with(&["Test Bear"]);
    let hatchling = play(&mut g, "Test Hatchling", None);
    devour(&mut g, &["Test Bear"]);
    assert!(flies_and_tramples(&mut g, hatchling));
    play(&mut g, "Test Blink", Some(hatchling));
    let [back] = named(&g, "Test Hatchling")[..] else {
        panic!("it returned");
    };
    assert!(!flies_and_tramples(&mut g, back));
}

#[test]
fn only_goblins_count_and_a_changeling_is_one() {
    for (food, gained) in [
        (&["Test Goblin", "Test Changeling", "Test Bear"][..], 4),
        (&["Test Goblin"], 2),
        (&["Test Bear"], 0),
        (&[], 0),
    ] {
        let mut g = with(&["Test Goblin", "Test Changeling", "Test Bear"]);
        let before = life(&g);
        play(&mut g, "Test Goblin Eater", None);
        devour(&mut g, food);
        g.pass_both();
        assert_eq!(life(&g) - before, gained, "devoured {food:?}");
    }
}

/// The number is read as the creature last existed (see CR 608.2h), so killing it in response to
/// its enters ability changes nothing.
#[test]
fn the_ability_counts_what_a_creature_that_has_left_devoured() {
    let mut g = with(&["Test Goblin", "Test Goblin", "Test Bear"]);
    let before = life(&g);
    let eater = play(&mut g, "Test Goblin Eater", None);
    devour(&mut g, &["Test Goblin", "Test Goblin", "Test Bear"]);
    play(&mut g, "Test Destroy", Some(eater));
    assert_eq!(named(&g, "Test Goblin Eater"), []);
    g.pass_both();
    assert_eq!(life(&g) - before, 4);
}

/// The first enters ability counts for the creature that left, and the second for the new object,
/// which devours again.
#[test]
fn each_ability_of_a_blinked_creature_counts_for_its_own_object() {
    let mut g = with(&["Test Goblin", "Test Goblin", "Test Goblin"]);
    let before = life(&g);
    let eater = play(&mut g, "Test Goblin Eater", None);
    devour(&mut g, &["Test Goblin", "Test Goblin"]);
    play(&mut g, "Test Blink", Some(eater));
    devour(&mut g, &["Test Goblin"]);
    g.pass_both();
    assert_eq!(
        life(&g) - before,
        2,
        "the new object's ability resolves first"
    );
    g.pass_both();
    assert_eq!(life(&g) - before, 6);
}

#[test]
fn a_creature_entering_as_a_copy_devours_and_counts_as_the_copied_one_does() {
    let mut g = with(&["Test Goblin Eater", "Test Goblin", "Test Bear"]);
    let copied = named(&g, "Test Goblin Eater")[0];
    let before = life(&g);
    play(&mut g, "Test Clone", None);
    // Whether to copy, or what: every question before devour's.
    while g.current().prompt.purpose != Purpose::Sacrifice {
        let d = g.current();
        if super::cast::index_of(&d, Opt::Yes).is_some() {
            g.pick(Opt::Yes);
        } else if super::cast::object_index(&d, copied).is_some() {
            g.pick_object(copied);
        } else {
            g.pick(Opt::Object(copied));
        }
    }
    devour(&mut g, &["Test Goblin", "Test Bear"]);
    g.pass_both();
    assert_eq!(life(&g) - before, 2);
}

/// A stack of identical tokens is offered once for each token, and each one devoured counts.
#[test]
fn some_tokens_of_a_stack_are_devoured_and_the_rest_stay() {
    let (t, mut s) = large_game_of(&CARDS, DECK);
    let me = refresh_and_decide(&t, &mut s).player;
    let stack = put_token_stack_on_battlefield(&t, &mut s, me, &GOBLIN, 5);
    let eater = *(s.library(me).iter())
        .find(|&&slot| s.definition_name(&t, slot) == "Test Goblin Eater")
        .expect("one in the library");
    let top = vellum_kernel::zone::Place::Top;
    s.move_object(&mut Sink::off(), eater, Zone::Hand, top)
        .unwrap();
    let before = s.player(me).life();
    let mut x = Scratch::new();
    let (mut cast, mut devoured) = (false, 0);
    loop {
        let d = refresh_and_decide(&t, &mut s);
        if cast && d.kind == DecisionKind::Priority && s.stack().is_empty() {
            break;
        }
        let wanted = |opt| match opt {
            Opt::Cast { slot, .. } => !cast && slot == eater,
            Opt::Object(slot) => devoured < 3 && slot == stack,
            Opt::Done => devoured == 3,
            _ => false,
        };
        let options = || (0..d.len()).filter_map(|i| d.candidates.option(Choice::at(i)));
        let at = (options().position(wanted))
            .or_else(|| options().position(|opt| matches!(opt, Opt::Pass)))
            .unwrap_or(0);
        if d.kind == DecisionKind::ChooseUpTo {
            assert_eq!(usize::from(d.prompt.most), 5 - devoured, "{d:?}");
            devoured += usize::from(devoured < 3);
        }
        cast |= matches!(options().nth(at), Some(Opt::Cast { .. }));
        apply(&mut s, &t, &mut x, &mut Replay, Choice::at(at));
    }
    assert_eq!(devoured, 3);
    assert_eq!(s.multiplicity(stack), 2);
    let counters = s.counters_of(eater, CounterKind::PlusOne);
    assert_eq!(counters, 3);
    assert_eq!(s.player(me).life() - before, 6);
}

/// Each creature devoured gives as many counters as there were creatures devoured, and the number
/// it devoured is still the number of creatures.
#[test]
fn devour_x_gives_the_square_of_the_creatures_devoured() {
    for (food, counters) in [
        (&["Test Bear"][..], 1),
        (&["Test Bear", "Test Goblin"], 4),
        (&["Test Bear", "Test Goblin", "Test Changeling"], 9),
    ] {
        let mut g = with(&["Test Bear", "Test Goblin", "Test Changeling"]);
        let before = life(&g);
        let hellion = play(&mut g, "Test Hellion", None);
        devour(&mut g, food);
        g.pass_both();
        assert_eq!(g.s.counters_of(hellion, CounterKind::PlusOne), counters);
        assert_eq!(life(&g) - before, food.len() as i64, "devoured {food:?}");
    }
}

/// Devouring nothing is allowed, and a 0/0 with no counters is put into the graveyard.
#[test]
fn devour_x_may_devour_nothing() {
    let mut g = with(&["Test Bear"]);
    let hellion = play(&mut g, "Test Hellion", None);
    devour(&mut g, &[]);
    g.decide();
    assert_eq!(g.s.object(hellion).zone(), Zone::Graveyard);
    assert_eq!(named(&g, "Test Bear").len(), 1);
}
