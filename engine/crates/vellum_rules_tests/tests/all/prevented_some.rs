//! "If a source an opponent controls would deal damage to you or a permanent you control, prevent 1
//! of that damage" ([`vellum_card::Rewrite::Prevent`]), and two effects that each have the next
//! creature to enter do so as a copy of another ([`vellum_card::Rewrite::EnterAsCopyOf`]), whose
//! order its controller chooses. No implemented card says the first, and the second needs two spells
//! whose cards tell the effects apart. Also a resolved spell that deals the damage to your creatures
//! to a chosen one instead ([`vellum_card::Rewrite::DealtTo`]).

use vellum_card::effect::build::{
    choose, creature as a_creature, permanents, replace_until, sequence, target, those, you, yours,
};
use vellum_card::phrases::damage_times;
use vellum_card::prelude::card;
use vellum_card::{
    Ability, CardDef, ChosenKind, Colors, DamageMatch, Duration, Effect, Face, Filter, Keywords,
    ManaCost, Objects, Players, Prompt, Purpose, Recipients, Replacement, Rewrite, TargetSpec,
    Types, Zone as CardZone,
};

use vellum_kernel::chosen::ChosenValue;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Recipient;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};

static OF_YOURS: DamageMatch = DamageMatch {
    source: Filter::Whose(&Players::EachOpponent),
    to: Some(Recipients::Both(
        Players::You,
        Objects::All {
            zone: CardZone::Battlefield,
            filter: Filter::Whose(&Players::You),
        },
    )),
    combat: None,
};
static BUCKLER: CardDef = card(
    "Test Buckler",
    &[FREE.types(Types::ARTIFACT).abilities(&[Ability::replacing(
        &Replacement::prevents_some_damage(&OF_YOURS, 1),
    )])],
);
static DOUBLER: CardDef = card(
    "Test Doubler",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&damage_times(&DamageMatch::ANY, 2))])],
);
static SMALL: CardDef = card(
    "Test Small",
    &[FREE.types(Types::CREATURE).power_toughness(2, 9)],
);
static BIG: CardDef = card(
    "Test Big",
    &[FREE.types(Types::CREATURE).power_toughness(5, 9)],
);
static PLAIN: CardDef = card(
    "Test Plain",
    &[FREE.types(Types::CREATURE).power_toughness(1, 1)],
);

static COPIES: Replacement = Replacement::next_enter_as_copies_of(&a_creature(), target());
static MIRROR: CardDef = card(
    "Test Mirror",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&replace_until(&COPIES, Duration::EndOfTurn))])],
);

static TO_YOUR_CREATURES: DamageMatch = DamageMatch {
    source: Filter::Any,
    to: Some(Recipients::Permanents(permanents(Filter::All(&[
        a_creature(),
        yours(),
    ])))),
    combat: None,
};
static STANDARD: CardDef = card(
    "Test Standard",
    &[FREE
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&sequence(&[
            choose(
                you(),
                permanents(Filter::All(&[a_creature(), yours()])),
                Prompt::new(Purpose::Choose).most(1),
            ),
            Effect::ReplaceDamage {
                matching: &TO_YOUR_CREATURES,
                rewrite: Rewrite::DealtTo(those()),
                duration: Duration::UntilYourNextTurn,
            },
        ]))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &BUCKLER, &DOUBLER, &SMALL, &BIG, &PLAIN, &MIRROR, &STANDARD, &ARBOR, &PAINTER, &MIMIC,
    &DEVOURER, &TRIBUTE,
]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (1, STANDARD.name),
    (3, BUCKLER.name),
    (1, DOUBLER.name),
    (2, SMALL.name),
    (2, BIG.name),
    (2, PLAIN.name),
    (2, MIRROR.name),
    (1, ARBOR.name),
    (1, PAINTER.name),
    (1, MIMIC.name),
    (1, DEVOURER.name),
    (1, TRIBUTE.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Deals `amount` noncombat damage from `source` to `to`, and returns how much was dealt.
fn deal(g: &mut Game, source: Slot, to: Recipient, amount: u8) -> u8 {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let source = g.s.object_ref(source);
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    crate::facade::combat::damage::deal(&mut game, source, to, amount, false).unwrap()
}

#[test]
fn one_of_each_damage_of_an_opponents_source_is_prevented() {
    let mut g = game();
    let mine = g.give(g.me, SMALL.name, Zone::Battlefield);
    let theirs = g.give(g.them, BIG.name, Zone::Battlefield);
    g.give(g.me, BUCKLER.name, Zone::Battlefield);
    let me = Recipient::Player(g.me);
    let to_mine = Recipient::Permanent(g.s.object_ref(mine));
    assert_eq!(deal(&mut g, theirs, me, 3), 2);
    assert_eq!(deal(&mut g, theirs, me, 1), 0);
    assert_eq!(deal(&mut g, theirs, to_mine, 3), 2);
    assert_eq!(deal(&mut g, mine, me, 3), 3, "your own source");
    let them = Recipient::Player(g.them);
    assert_eq!(deal(&mut g, mine, them, 3), 3, "to an opponent");
    g.give(g.me, BUCKLER.name, Zone::Battlefield);
    assert_eq!(deal(&mut g, theirs, me, 3), 1, "two permanents that say it");
}

/// Offered first, the prevention applies before the multiplier: 3 is 2 and then 4.
#[test]
fn the_prevention_is_ordered_with_a_multiplier() {
    let mut g = game();
    let theirs = g.give(g.them, BIG.name, Zone::Battlefield);
    g.give(g.me, BUCKLER.name, Zone::Battlefield);
    g.give(g.them, DOUBLER.name, Zone::Battlefield);
    let me = Recipient::Player(g.me);
    assert_eq!(deal(&mut g, theirs, me, 3), 4);
}

/// Casts the one of `alike` that is offered, as like cards in a hand are offered once.
fn cast_one(g: &mut Game, alike: [Slot; 2]) -> Slot {
    let slot = (alike.into_iter().find(|&slot| g.offers_cast(slot))).expect("one is offered");
    g.pick(cast(slot));
    slot
}

#[test]
fn the_controller_orders_two_copies_and_both_are_used_up() {
    let mut g = game();
    let small = g.give(g.them, SMALL.name, Zone::Battlefield);
    let big = g.give(g.them, BIG.name, Zone::Battlefield);
    let mirrors = [(); 2].map(|()| g.give(g.me, MIRROR.name, Zone::Hand));
    let plains = [(); 2].map(|()| g.give(g.me, PLAIN.name, Zone::Hand));
    for original in [small, big] {
        cast_one(&mut g, mirrors);
        g.pick_object(original);
        g.pass_both();
    }
    let first = cast_one(&mut g, plains);
    g.pass_both();
    assert_eq!(g.current().kind, DecisionKind::ChooseObject);
    g.pick(Opt::Object(small));
    assert_eq!(g.s.power(&g.t, first), 2);
    let second = cast_one(&mut g, plains);
    g.pass_both();
    assert_eq!(g.s.power(&g.t, second), 1);
}

#[test]
fn a_creature_land_asks_what_the_creature_it_will_copy_asks() {
    let mut g = game();
    g.give(g.them, PAINTER.name, Zone::Battlefield);
    let mirror = g.give(g.me, MIRROR.name, Zone::Hand);
    let arbor = g.give(g.me, ARBOR.name, Zone::Hand);
    // The only creature, so it is targeted without asking.
    g.pick(cast(mirror));
    g.pass_both();
    g.pick(Opt::PlayLand(arbor));
    g.pick(Opt::Number(RED));
    assert_eq!(g.current().prompt.purpose, Purpose::Riot);
    assert_eq!(
        g.s.object(arbor).zone(),
        Zone::Hand,
        "asked before it moves"
    );
    g.pick(Opt::Yes);
    assert_eq!(g.s.chosen(arbor), Some(ChosenValue::Color(Colors::RED)));
    assert_eq!(g.s.power(&g.t, arbor), 4);
}

/// A game in which the next creature to enter has two effects that would have it enter as a
/// copy, of the Painter and of the Small, and the land is being played. Returns the three.
fn arbor_under_two_effects() -> (Game, [Slot; 3]) {
    let mut g = game();
    let painter = g.give(g.them, PAINTER.name, Zone::Battlefield);
    let small = g.give(g.them, SMALL.name, Zone::Battlefield);
    let mirrors = [(); 2].map(|()| g.give(g.me, MIRROR.name, Zone::Hand));
    let arbor = g.give(g.me, ARBOR.name, Zone::Hand);
    for original in [painter, small] {
        cast_one(&mut g, mirrors);
        g.pick_object(original);
        g.pass_both();
    }
    g.pick(Opt::PlayLand(arbor));
    assert_eq!(g.current().prompt.purpose, Purpose::EnterAsCopy);
    assert_eq!(
        g.s.object(arbor).zone(),
        Zone::Hand,
        "asked before it moves"
    );
    (g, [painter, small, arbor])
}

#[test]
fn a_creature_land_under_two_effects_asks_which_applies_last() {
    let (mut g, [painter, _, arbor]) = arbor_under_two_effects();
    g.pick(Opt::Object(painter));
    g.pick(Opt::Number(RED));
    g.pick(Opt::No);
    g.decide();
    assert_eq!(g.s.chosen(arbor), Some(ChosenValue::Color(Colors::RED)));
    assert_eq!(g.s.power(&g.t, arbor), 3);
    assert!(g.s.derived(arbor).keywords.contains(Keywords::HASTE));

    // The other order asks none of the Painter's questions.
    let (mut g, [_, small, arbor]) = arbor_under_two_effects();
    g.pick(Opt::Object(small));
    g.decide();
    assert_eq!(g.s.object(arbor).zone(), Zone::Battlefield);
    assert_eq!(g.s.power(&g.t, arbor), 2);
}

/// A game in which the land is being played while the next creature to enter does so as a
/// copy of `original`, the only creature. Returns both.
fn arbor_copying(original: &CardDef) -> (Game, [Slot; 2]) {
    let mut g = game();
    let original = g.give(g.them, original.name, Zone::Battlefield);
    let mirror = g.give(g.me, MIRROR.name, Zone::Hand);
    let arbor = g.give(g.me, ARBOR.name, Zone::Hand);
    g.pick(cast(mirror));
    g.pass_both();
    g.pick(Opt::PlayLand(arbor));
    (g, [original, arbor])
}

#[test]
fn a_creature_land_that_will_copy_a_devourer_asks_what_to_sacrifice() {
    let mut g = game();
    let food = g.give(g.me, PLAIN.name, Zone::Battlefield);
    let devourer = g.give(g.them, DEVOURER.name, Zone::Battlefield);
    let mirror = g.give(g.me, MIRROR.name, Zone::Hand);
    let arbor = g.give(g.me, ARBOR.name, Zone::Hand);
    g.pick(cast(mirror));
    g.pick_object(devourer);
    g.pass_both();
    g.pick(Opt::PlayLand(arbor));
    assert_eq!(g.current().prompt.purpose, Purpose::Sacrifice);
    assert_eq!(g.s.object(arbor).zone(), Zone::Hand);
    g.pick(Opt::Object(food));
    g.decide();
    assert_eq!(g.s.object(food).zone(), Zone::Graveyard);
    assert_eq!(g.s.power(&g.t, arbor), 2);
}

#[test]
fn a_creature_land_that_will_copy_a_tribute_creature_asks_an_opponent() {
    let (mut g, [_, arbor]) = arbor_copying(&TRIBUTE);
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::Tribute);
    assert_eq!(d.player, g.them);
    assert_eq!(g.s.object(arbor).zone(), Zone::Hand);
    g.pick(Opt::Yes);
    g.decide();
    assert_eq!(g.s.power(&g.t, arbor), 3);
}

#[test]
fn a_creature_land_that_will_copy_a_copier_asks_what_to_copy() {
    let mut g = game();
    let mimic = g.give(g.them, MIMIC.name, Zone::Battlefield);
    let painter = g.give(g.them, PAINTER.name, Zone::Battlefield);
    let mirror = g.give(g.me, MIRROR.name, Zone::Hand);
    let arbor = g.give(g.me, ARBOR.name, Zone::Hand);
    g.pick(cast(mirror));
    g.pick_object(mimic);
    g.pass_both();
    g.pick(Opt::PlayLand(arbor));
    g.pick(Opt::Object(painter));
    g.pick(Opt::Number(RED));
    g.pick(Opt::No);
    g.decide();
    assert_eq!(g.s.power(&g.t, arbor), 3);
    assert!(g.s.derived(arbor).keywords.contains(Keywords::HASTE));
}

#[test]
fn damage_to_your_creatures_is_dealt_to_the_chosen_one_until_it_leaves() {
    let mut g = game();
    let theirs = g.give(g.them, BIG.name, Zone::Battlefield);
    let small = g.give(g.me, SMALL.name, Zone::Battlefield);
    let chosen = g.give(g.me, BIG.name, Zone::Battlefield);
    let spell = g.give(g.me, STANDARD.name, Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
    g.pick_object(chosen);
    let to_small = Recipient::Permanent(g.s.object_ref(small));
    let to_chosen = Recipient::Permanent(g.s.object_ref(chosen));
    let to_theirs = Recipient::Permanent(g.s.object_ref(theirs));
    deal(&mut g, theirs, to_small, 2);
    assert_eq!(g.s.object(small).damage(), 0);
    assert_eq!(g.s.object(chosen).damage(), 2);
    deal(&mut g, theirs, to_chosen, 1);
    assert_eq!(
        g.s.object(chosen).damage(),
        3,
        "its own damage is dealt once"
    );
    deal(&mut g, small, to_theirs, 1);
    assert_eq!(g.s.object(theirs).damage(), 1, "not a creature you control");
    let me = Recipient::Player(g.me);
    deal(&mut g, theirs, me, 1);
    assert_eq!(g.s.object(chosen).damage(), 3, "nor you");
    let later = g.give(g.me, PLAIN.name, Zone::Battlefield);
    let to_later = Recipient::Permanent(g.s.object_ref(later));
    deal(&mut g, theirs, to_later, 1);
    assert_eq!(g.s.object(chosen).damage(), 4, "one that came later");
    g.s.move_object(
        &mut crate::facade::replacement::event::Sink::off(),
        chosen,
        Zone::Graveyard,
        crate::facade::zone::Place::Top,
    )
    .unwrap();
    deal(&mut g, theirs, to_small, 2);
    assert_eq!(g.s.object(small).damage(), 2, "the chosen one has left");
}

/// Red among the colors offered, in their printed order.
const RED: u8 = 3;
static ARBOR: CardDef = card(
    "Test Arbor",
    &[FREE
        .types(Types::LAND.union(Types::CREATURE))
        .power_toughness(1, 1)],
);
static PAINTER: CardDef = card(
    "Test Painter",
    &[FREE
        .types(Types::CREATURE)
        .power_toughness(3, 9)
        .abilities(&[
            Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
            Ability::riot(),
        ])],
);
static MIMIC: CardDef = card(
    "Test Mimic",
    &[FREE
        .types(Types::CREATURE)
        .power_toughness(0, 9)
        .abilities(&[Ability::replacing(&Replacement::enter_as_copy(
            &Filter::Types(Types::CREATURE),
            None,
        ))])],
);

static DEVOURER: CardDef = card(
    "Test Devourer",
    &[FREE
        .types(Types::CREATURE)
        .power_toughness(1, 9)
        .abilities(&[Ability::devour(1)])],
);
static TRIBUTE: CardDef = card(
    "Test Tribute",
    &[FREE
        .types(Types::CREATURE)
        .power_toughness(1, 9)
        .abilities(&[Ability::tribute(2)])],
);

static BOLT: CardDef = card(
    "Test Damage",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&vellum_card::effect::build::deal_damage_to_any_target(2))])],
);

/// The creature chosen as the new recipient also doubles damage. Its ability and the
/// resolved spell must be distinct choices even though both refer to that creature.
#[test]
fn a_chosen_creatures_own_replacement_is_offered_separately() {
    static GUARD: CardDef = card(
        "Test Guard",
        &[FREE
            .types(Types::CREATURE)
            .power_toughness(2, 9)
            .abilities(&[Ability::replacing(&damage_times(&DamageMatch::ANY, 2))])],
    );
    static TABLE: CardTable = CardTable::new(&[&LAND, &SMALL, &STANDARD, &GUARD, &BOLT]);
    let mut g = Game::with(
        &TABLE,
        &[
            (30, LAND.name),
            (1, SMALL.name),
            (1, STANDARD.name),
            (1, GUARD.name),
            (1, BOLT.name),
        ],
        Profile::EXACT,
    );
    let small = g.give(g.me, SMALL.name, Zone::Battlefield);
    let guard = g.give(g.me, GUARD.name, Zone::Battlefield);
    let spell = g.give(g.me, STANDARD.name, Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
    g.pick_object(guard);
    let bolt = g.give(g.me, BOLT.name, Zone::Hand);
    g.pick(cast(bolt));
    g.pick(Opt::Object(small));
    g.pass_both();
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::ChooseObject);
    assert!(super::cast::index_of(&d, Opt::Object(guard)).is_some());
    assert!(super::cast::index_of(&d, Opt::Object(spell)).is_some());
    g.pick(Opt::Object(spell));
    assert_eq!(g.s.object(guard).damage(), 4);
    assert_eq!(g.s.object(small).damage(), 0);
}

#[test]
fn two_redirections_to_the_same_creature_need_no_choice() {
    static AGAIN: CardDef = card("Test Again", STANDARD.faces);
    static TABLE: CardTable = CardTable::new(&[&LAND, &SMALL, &BIG, &STANDARD, &AGAIN, &BOLT]);
    let mut g = Game::with(
        &TABLE,
        &[
            (30, LAND.name),
            (1, SMALL.name),
            (1, BIG.name),
            (1, STANDARD.name),
            (1, AGAIN.name),
            (1, BOLT.name),
        ],
        Profile::EXACT,
    );
    let small = g.give(g.me, SMALL.name, Zone::Battlefield);
    let big = g.give(g.me, BIG.name, Zone::Battlefield);
    for name in [STANDARD.name, AGAIN.name] {
        let spell = g.give(g.me, name, Zone::Hand);
        g.pick(cast(spell));
        g.pass_both();
        g.pick_object(big);
    }
    let bolt = g.give(g.me, BOLT.name, Zone::Hand);
    g.pick(cast(bolt));
    g.pick(Opt::Object(small));
    g.pass_both();
    assert_eq!(g.s.object(big).damage(), 2);
    assert_eq!(g.s.object(small).damage(), 0);
}
