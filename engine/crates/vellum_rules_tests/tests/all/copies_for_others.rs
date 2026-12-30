//! "Whenever a player casts an instant or sorcery spell that targets only a single Golem, that player
//! copies that spell for each other Golem that spell could target": the Golem that the spell targets
//! gets no copy, whichever it is and whoever controls it ([CR 707.10d]), on test-only cards.
//!
//! [CR 707.10d]: https://yawgatog.com/resources/magic-rules/#R70710d

use vellum_card::SpecIx;
use vellum_card::prelude::*;
use vellum_kernel::Number as _;

use super::LAND;
use super::cast::{Game, cast};
use super::stacks::{
    cast_the_spell, large_game_of, put_token_stack_on_battlefield, refresh_and_decide,
};
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone as In;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const GOLEMS: Objects = permanents(Filter::Subtype(Subtype::Golem));

/// "An instant or sorcery spell that targets only a single Golem".
const AIMED_AT_ONE: Trigger = Trigger::casts(
    Players::EachPlayer,
    Filter::All(&[
        instant_or_sorcery(),
        Filter::Targets {
            what: &Recipients::Permanents(GOLEMS),
            only: true,
        },
    ]),
);

static COPY: Effect = Effect::OnStack(StackEffect::CopyForEachLegal {
    of: Objects::TriggeredOn,
    among: &permanents(Filter::All(&[
        Filter::Subtype(Subtype::Golem),
        Filter::CouldBeTargetedBy(&Objects::TriggeredOn),
    ])),
});

static FORGER: CardDef = card(
    "Test Forger",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(&AIMED_AT_ONE).effect(&COPY)])],
);

/// "If you would copy a spell one or more times, instead copy it that many times plus an additional
/// time. You may choose new targets for the additional copy."
static STAFF: CardDef = card(
    "Test Forging Staff",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::replacing(&Replacement::copies_spell_again(
            Players::You,
        ))])],
);

const fn golem(keywords: Keywords) -> Face {
    Face::EMPTY
        .types(Types::CREATURE)
        .subtypes(Subtypes::of(&[Subtype::Golem]))
        .keywords(keywords)
        .power_toughness(3, 3)
}

static GOLEM: CardDef = card("Test Statue", &[golem(Keywords::NONE)]);
static SHROUDED: CardDef = card("Test Shrouded Statue", &[golem(Keywords::SHROUD)]);

/// "Put a +1/+1 counter on target creature." for {0}.
static GROWTH: CardDef = card(
    "Test Growth",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .targeting(&[TargetSpec::creature()])
            .effect(&add_counters(target(), CounterKind::PlusOne, 1))])],
);

/// "Put a +1/+1 counter on target creature. Put a +1/+1 counter on target creature." for {0}.
static TWIN_GROWTH: CardDef = card(
    "Test Twin Growth",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .targeting(&[TargetSpec::creature(), TargetSpec::creature()])
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                add_counters(Objects::Target(SpecIx::new(1)), CounterKind::PlusOne, 1),
            ]))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &FORGER,
    &STAFF,
    &GOLEM,
    &SHROUDED,
    &GROWTH,
    &TWIN_GROWTH,
]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (2, FORGER.name),
    (1, STAFF.name),
    (8, GOLEM.name),
    (2, SHROUDED.name),
    (4, GROWTH.name),
    (4, TWIN_GROWTH.name),
];

/// A game with the enchantment and two Golems of the active player's and one of the opponent's.
fn game() -> (Game, [Slot; 3]) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    g.give(me, FORGER.name, In::Battlefield);
    let golems = [me, me, them].map(|player| g.give(player, GOLEM.name, In::Battlefield));
    (g, golems)
}

/// `player` casts `name` at `aim`, once for each target.
fn cast_at(g: &mut Game, player: Seat, name: &str, aim: Slot) {
    g.main(player);
    let spell = g.give(player, name, In::Hand);
    g.pick(cast(spell));
    while g.current().kind == DecisionKind::Target {
        g.pick_object(aim);
    }
    assert_eq!(g.s.stack().len(), 2, "the spell and the trigger");
}

/// Lets everything resolve, in the first order offered.
fn resolve(g: &mut Game) {
    while g.current().kind != DecisionKind::Priority || !g.s.stack().is_empty() {
        g.choose(Choice(0));
    }
}

fn counters(g: &Game, slots: &[Slot]) -> Vec<u8> {
    (slots.iter())
        .map(|&slot| g.s.counters_of(slot, CounterKind::PlusOne))
        .collect()
}

#[test]
fn each_golem_gets_the_spell_once() {
    let (mut g, golems) = game();
    let me = g.me;
    cast_at(&mut g, me, GROWTH.name, golems[0]);
    g.pass_both();
    // The trigger has resolved: one copy for each of the two others, which their controller orders.
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
    assert_eq!(g.s.stack().len(), 3);
    resolve(&mut g);
    assert_eq!(counters(&g, &golems), [1, 1, 1]);
}

/// The opponent of the enchantment's controller controls the copies of a spell they cast.
/// The extra copy is one for the whole event. It stands among the others as the Golem that the
/// original targets, so its controller puts it on the stack between them, with a new target.
#[test]
fn an_extra_copy_goes_where_its_controller_says_with_a_target_of_its_own() {
    let (mut g, golems) = game();
    let me = g.me;
    g.give(me, STAFF.name, In::Battlefield);
    cast_at(&mut g, me, GROWTH.name, golems[0]);
    g.pass_both();
    g.pick_object(golems[1]);
    g.pick_object(golems[0]);
    assert_eq!(g.current().prompt.purpose, Purpose::Retarget);
    g.pick(Opt::Object(golems[2]));
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(
        g.s.stack().len(),
        4,
        "the spell, two copies and the extra one"
    );
    for expected in [[0, 0, 1], [0, 0, 2], [0, 1, 2], [1, 1, 2]] {
        g.pass_both();
        assert_eq!(counters(&g, &golems), expected);
    }
}

/// With no other Golem the spell is copied no times, so there is no extra copy.
#[test]
fn no_extra_copy_is_made_where_no_other_golem_could_be_targeted() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    for name in [FORGER.name, STAFF.name] {
        g.give(me, name, In::Battlefield);
    }
    let only = g.give(me, GOLEM.name, In::Battlefield);
    cast_at(&mut g, me, GROWTH.name, only);
    resolve(&mut g);
    assert_eq!(counters(&g, &[only]), [1]);
}

#[test]
fn the_caster_controls_the_copies() {
    let (mut g, golems) = game();
    let them = g.them;
    cast_at(&mut g, them, GROWTH.name, golems[2]);
    g.pass_both();
    while g.current().kind != DecisionKind::Priority {
        assert_eq!(g.current().player, them, "the caster orders the copies");
        g.choose(Choice(0));
    }
    assert_eq!(g.s.stack().len(), 3);
    assert!(g.s.stack().iter().all(|entry| entry.controller() == them));
    resolve(&mut g);
    assert_eq!(counters(&g, &golems), [1, 1, 1]);
}

#[test]
fn a_golem_that_cant_be_targeted_gets_no_copy() {
    let (mut g, golems) = game();
    let me = g.me;
    let shrouded = g.give(me, SHROUDED.name, In::Battlefield);
    cast_at(&mut g, me, GROWTH.name, golems[0]);
    resolve(&mut g);
    assert_eq!(counters(&g, &golems), [1, 1, 1]);
    assert_eq!(counters(&g, &[shrouded]), [0]);
}

#[test]
fn a_spell_with_two_targets_that_are_one_golem_is_copied_for_the_others() {
    let (mut g, golems) = game();
    let me = g.me;
    cast_at(&mut g, me, TWIN_GROWTH.name, golems[0]);
    resolve(&mut g);
    assert_eq!(counters(&g, &golems), [2, 2, 2]);
}

/// The others get their copies though the Golem that the spell targets has left.
#[test]
fn the_targeted_golem_may_have_left_before_the_ability_resolves() {
    let (mut g, golems) = game();
    let me = g.me;
    cast_at(&mut g, me, GROWTH.name, golems[0]);
    (g.s.move_object(&mut Sink::off(), golems[0], In::Graveyard, Place::Top)).unwrap();
    resolve(&mut g);
    assert_eq!(counters(&g, &golems[1..]), [1, 1]);
}

/// In a stack of three like tokens only the one that the spell targets is left out.
#[test]
fn each_other_token_of_a_stack_gets_a_copy() {
    let (t, mut s) = large_game_of(&CARDS, DECK);
    let me = refresh_and_decide(&t, &mut s).player;
    put_token_stack_on_battlefield(&t, &mut s, me, &FORGER, 1);
    let golems = put_token_stack_on_battlefield(&t, &mut s, me, &GOLEM, 3);
    cast_the_spell(&t, &mut s, GROWTH.name, golems);
    refresh_and_decide(&t, &mut s);
    let each: Vec<_> = (s.battlefield().iter())
        .filter(|&&slot| s.definition_name(&t, slot) == GOLEM.name)
        .map(|&slot| (s.multiplicity(slot), s.derived(slot).power))
        .collect();
    let grown: u64 = (each.iter())
        .filter(|(_, power)| power.to_i64() == 4)
        .map(|&(count, _)| count)
        .sum();
    assert_eq!(grown, 3, "{each:?}");
}
