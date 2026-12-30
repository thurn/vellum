//! Effects on damage that have the spell or permanent that began them do something: a spell deals as much
//! to the source's controller, or a permanent loses counters or its controller loses cards instead of the
//! damage. Also the damage of a chosen source dealt to its controller, and combat damage between
//! creatures doubled.

use vellum_card::effect::build::{
    destroy, exile_prevented_from_library, multiply_combat_damage_between_creatures,
    next_damage_to_you_also_to_its_controller, prevent_next_from_chosen_source_then,
    redirect_next_from_chosen_source_to_its_controller, remove_counters_instead_of_damage_to_you,
    target,
};
use vellum_card::phrases::damage_times;
use vellum_card::prelude::card;
use vellum_card::{
    Ability, Amount, CardDef, Cost, CounterKind, DamageMatch, Duration, Effect, Filter, Objects,
    Players, Recipients, Replacement, TargetSpec, Types, Zone as CardZone,
};

use super::{FREE, activates, deal};
use crate::LAND;
use crate::cast::{Game, cast};
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Recipient;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

/// "{0}: This creature deals 2 damage to each creature and each player."
static STORMER: CardDef = card(
    "Test Stormer",
    &[FREE
        .types(Types::CREATURE)
        .power_toughness(5, 9)
        .abilities(
            &[Ability::activated(Cost::NONE).effect(&Effect::DealDamage {
                to: Recipients::Both(
                    Players::EachPlayer,
                    Objects::All {
                        zone: CardZone::Battlefield,
                        filter: Filter::Types(Types::CREATURE),
                    },
                ),
                amount: Amount::Fixed(2),
            })],
        )],
);

static EYE: CardDef = card(
    "Test Eye",
    &[FREE
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&next_damage_to_you_also_to_its_controller())])],
);
static REFLECT: CardDef = card(
    "Test Reflect",
    &[FREE.types(Types::INSTANT).abilities(&[
        Ability::spell().effect(&redirect_next_from_chosen_source_to_its_controller())
    ])],
);
static FURY: CardDef = card(
    "Test Fury",
    &[FREE
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&multiply_combat_damage_between_creatures(2))])],
);
/// "{0}: The next time a source of your choice would deal damage to you this turn, prevent that damage.
/// Exile cards from the top of your library equal to the damage prevented this way."
static MASK: CardDef = card(
    "Test Mask",
    &[FREE.types(Types::ARTIFACT).abilities(&[
        Ability::activated(Cost::NONE).effect(&prevent_next_from_chosen_source_then(1)),
        Ability::replacing(&Replacement::IF_PREVENTED).effect(&exile_prevented_from_library()),
    ])],
);
/// "{0}: For each 1 damage that would be dealt to you until your next upkeep, you remove a depletion
/// counter from this enchantment instead."
static ECHO: CardDef = card(
    "Test Echo",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE).effect(
            &remove_counters_instead_of_damage_to_you(
                CounterKind::Depletion,
                Duration::UntilYourNextUpkeep,
            ),
        )])],
);
/// "If a source would deal damage to a permanent or player, it deals double that damage instead."
static FURNACE: CardDef = card(
    "Test Furnace",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&damage_times(&DamageMatch::ANY, 2))])],
);

static MURDER: CardDef = card(
    "Test Murder",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy(target()))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &STORMER, &EYE, &REFLECT, &FURY, &MASK, &ECHO, &FURNACE, &MURDER,
]);
const DECK: &Decklist = &[
    (40, LAND.name),
    (3, STORMER.name),
    (2, EYE.name),
    (1, REFLECT.name),
    (1, FURY.name),
    (2, MASK.name),
    (2, ECHO.name),
    (1, FURNACE.name),
    (1, MURDER.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Its ability is activated and resolves.
fn resolves(g: &mut Game, slot: Slot) {
    activates(g, slot);
    g.pass_both();
}

/// I cast the card, which resolves, and choose `source` where it asks for one.
fn casts(g: &mut Game, name: &str, source: Option<Slot>) -> Slot {
    let spell = g.give(g.me, name, Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
    if let Some(source) = source {
        g.pick_object(source);
    }
    spell
}

fn lives(g: &Game) -> (i32, i32) {
    let life = |player: Seat| i32::from(g.s.player(player).life());
    (life(g.me), life(g.them))
}

fn stormers(g: &mut Game) -> [Slot; 2] {
    let of = |g: &mut Game, player| g.give(player, STORMER.name, Zone::Battlefield);
    [of(g, g.them), of(g, g.me)]
}

#[test]
fn a_chosen_source_and_the_spell_each_deal_the_next_damage_once() {
    let mut g = game();
    let [theirs, mine] = stormers(&mut g);
    casts(&mut g, EYE.name, Some(theirs));
    let me = Recipient::Player(g.me);
    deal(&mut g, mine, me, 1, false);
    assert_eq!(lives(&g), (19, 20), "another source");
    deal(&mut g, theirs, me, 3, true);
    assert_eq!(lives(&g), (16, 17));
    deal(&mut g, theirs, me, 3, false);
    assert_eq!(lives(&g), (13, 17), "used up");
}

/// My own source deals the damage to me, and so does the spell.
#[test]
fn the_controller_of_the_source_may_be_the_damaged_player() {
    let mut g = game();
    let [_, mine] = stormers(&mut g);
    casts(&mut g, EYE.name, Some(mine));
    let me = Recipient::Player(g.me);
    deal(&mut g, mine, me, 3, false);
    assert_eq!(lives(&g), (14, 20));
}

/// The creature is destroyed while its ability waits to resolve: its last controller is dealt as much.
#[test]
fn the_last_controller_of_a_source_that_left_is_dealt_as_much() {
    let mut g = game();
    let theirs = g.give(g.them, STORMER.name, Zone::Battlefield);
    let murder = g.give(g.me, MURDER.name, Zone::Hand);
    casts(&mut g, EYE.name, None);
    if g.current().kind == DecisionKind::ChooseObject {
        g.pick_object(theirs);
    }
    g.main(g.them);
    activates(&mut g, theirs);
    g.pick(Opt::Pass);
    // The Stormer is the only creature, so the spell asks for no target.
    g.pick(cast(murder));
    g.pass_both();
    assert_eq!(g.s.object(theirs).zone(), Zone::Graveyard);
    g.pass_both();
    assert_eq!(lives(&g), (18, 16));
}

/// 2 damage doubled to 4 is dealt to me, and 4 to them by the spell, which nothing doubles again (see CR
/// 614.5). The storm itself deals them 4 as well.
#[test]
fn as_much_as_the_damage_doubled_before_is_dealt_and_not_doubled_again() {
    let mut g = game();
    let [theirs, _] = stormers(&mut g);
    let furnace = g.give(g.me, FURNACE.name, Zone::Battlefield);
    casts(&mut g, EYE.name, Some(theirs));
    g.main(g.them);
    resolves(&mut g, theirs);
    g.pick(Opt::Object(furnace));
    assert_eq!(lives(&g), (16, 12));
}

/// The spell deals 2 before the shield prevents mine, and nothing if the shield comes first.
#[test]
fn a_prevention_applied_later_leaves_the_second_damage() {
    for (eye_first, life) in [(true, 16), (false, 18)] {
        let mut g = game();
        let [theirs, _] = stormers(&mut g);
        let mask = g.give(g.me, MASK.name, Zone::Battlefield);
        let eye = casts(&mut g, EYE.name, Some(theirs));
        resolves(&mut g, mask);
        g.pick_object(theirs);
        g.main(g.them);
        resolves(&mut g, theirs);
        g.pick(Opt::Object(if eye_first { eye } else { mask }));
        assert_eq!(lives(&g), (20, life), "eye first: {eye_first}");
    }
}

#[test]
fn all_that_a_chosen_source_deals_at_once_is_dealt_to_its_controller() {
    let mut g = game();
    let [theirs, mine] = stormers(&mut g);
    casts(&mut g, REFLECT.name, Some(theirs));
    g.main(g.them);
    resolves(&mut g, theirs);
    // 2 to each of two players and two creatures.
    assert_eq!(lives(&g), (20, 12));
    assert_eq!(g.s.object(mine).damage(), 0);
    resolves(&mut g, theirs);
    assert_eq!(lives(&g), (18, 10));
    assert_eq!(g.s.object(mine).damage(), 2);
}

#[test]
fn as_many_cards_as_the_damage_prevented_are_exiled_at_once() {
    let mut g = game();
    let [theirs, _] = stormers(&mut g);
    let mask = g.give(g.me, MASK.name, Zone::Battlefield);
    resolves(&mut g, mask);
    g.pick_object(theirs);
    let held = g.s.library(g.me).len();
    let me = Recipient::Player(g.me);
    deal(&mut g, theirs, me, 3, false);
    assert_eq!((lives(&g).0, g.s.library(g.me).len()), (20, held - 3));
    deal(&mut g, theirs, me, 3, false);
    assert_eq!((lives(&g).0, g.s.library(g.me).len()), (17, held - 3));
}

/// More damage than the library holds cards is prevented all the same.
#[test]
fn a_short_library_is_exiled_whole() {
    let mut g = game();
    let [theirs, _] = stormers(&mut g);
    let mask = g.give(g.me, MASK.name, Zone::Battlefield);
    resolves(&mut g, mask);
    g.pick_object(theirs);
    let me = Recipient::Player(g.me);
    deal(&mut g, theirs, me, 90, false);
    assert_eq!((lives(&g).0, g.s.library(g.me).len()), (20, 0));
}

fn depleted(g: &mut Game, counters: u8) -> Slot {
    let echo = g.give(g.me, ECHO.name, Zone::Battlefield);
    g.s.board()
        .set_counters(echo, CounterKind::Depletion, counters)
        .unwrap();
    resolves(g, echo);
    echo
}

#[test]
fn counters_are_removed_instead_of_damage_also_when_there_are_too_few() {
    let mut g = game();
    let [theirs, mine] = stormers(&mut g);
    let echo = depleted(&mut g, 3);
    let me = Recipient::Player(g.me);
    let them = Recipient::Player(g.them);
    for (source, amount, left) in [(theirs, 2, 1), (mine, 5, 0), (theirs, 1, 0)] {
        deal(&mut g, source, me, amount, false);
        assert_eq!(g.s.counters_of(echo, CounterKind::Depletion), left);
    }
    deal(&mut g, theirs, them, 1, false);
    assert_eq!(lives(&g), (20, 19));
    // The effect lasts though the enchantment has left.
    g.s.move_object(
        &mut crate::facade::replacement::event::Sink::off(),
        echo,
        Zone::Graveyard,
        crate::facade::zone::Place::Top,
    )
    .unwrap();
    deal(&mut g, theirs, me, 4, false);
    assert_eq!(lives(&g), (20, 19));
}

#[test]
fn the_damaged_player_chooses_which_of_two_enchantments_loses_counters() {
    let mut g = game();
    let [theirs, _] = stormers(&mut g);
    let echoes = [3, 3].map(|counters| depleted(&mut g, counters));
    g.main(g.them);
    resolves(&mut g, theirs);
    g.pick(Opt::Object(echoes[1]));
    let left = echoes.map(|echo| g.s.counters_of(echo, CounterKind::Depletion));
    assert_eq!((lives(&g).0, left), (20, [3, 1]));
}

/// Also of a creature that arrives later, but neither damage to a player nor any that is no combat damage.
#[test]
fn combat_damage_between_creatures_is_doubled() {
    let mut g = game();
    let [theirs, mine] = stormers(&mut g);
    casts(&mut g, FURY.name, None);
    let late = g.give(g.me, STORMER.name, Zone::Battlefield);
    let me = Recipient::Player(g.me);
    let on = |g: &Game, slot| Recipient::Permanent(g.s.object_ref(slot));
    let (to_mine, to_late) = (on(&g, mine), on(&g, late));
    deal(&mut g, theirs, to_mine, 2, true);
    deal(&mut g, theirs, to_late, 1, true);
    deal(&mut g, theirs, to_late, 1, false);
    deal(&mut g, late, to_mine, 1, true);
    deal(&mut g, theirs, me, 3, true);
    assert_eq!(g.s.object(mine).damage(), 6);
    assert_eq!(g.s.object(late).damage(), 3);
    assert_eq!(lives(&g).0, 17);
}
