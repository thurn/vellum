//! "Starting with you, each player chooses ...": the choices of an instruction every player
//! carries out begin with the ability's controller instead of the active player (CR 101.4), and
//! what the players chose is then exiled together.

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast, object_index};
use super::target_chosen_by_another::{Pod, choose_object, offered};
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::TurnStep;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

/// Each player chooses up to one creature the opponents of the ability's controller control.
static CHOICE: Effect = may_choose(
    that_player(),
    cards_in(
        Zone::Battlefield,
        &Players::EachOpponent,
        Filter::Types(Types::CREATURE),
    ),
    Prompt::new(Purpose::Choose).most(1),
);

/// The same choice as an instant, in the order from its caster and in the ordinary turn order.
static FROM_YOU: CardDef = card(
    "Test From You",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell().effect(&sequence(&[
            starting_with_you(Players::EachPlayer, &CHOICE),
            exile(those()),
        ]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static FROM_ACTIVE: CardDef = card(
    "Test From Active",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell().effect(&sequence(&[
            for_each_player(Players::EachPlayer, &CHOICE),
            exile(those()),
        ]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static BEAR: CardDef = card(
    "Test Bear",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// A second kind of creature, so that the two of the opponent are not interchangeable.
static OX: CardDef = card(
    "Test Ox",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(4),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Choose a nonland permanent you don't control, then each other player chooses a nonland
/// permanent they don't control that hasn't been chosen this way. Destroy all other nonland
/// permanents."
static FEW: CardDef = card(
    "Test Few",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&sequence(&[
            Effect::Choice(ChoiceEffect::EachChoosesUnchosenOfOthers(nonland())),
            destroy(except_those(&permanents(nonland()))),
        ]))])],
);
static ELK: CardDef = card(
    "Test Elk",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(3, 3)],
);
static WOLF: CardDef = card(
    "Test Wolf",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(4, 4)],
);
static ARTIFACT_LAND: CardDef = card(
    "Test Artifact Land",
    &[Face::EMPTY.types(Types::ARTIFACT.union(Types::LAND))],
);
/// "Choose target player and another target player. The first controls the second during the
/// second's next turn, and the second controls the first during the first's next turn."
static CRUEL: CardDef = card(
    "Test Cruel",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell()
            .targeting(&[TargetSpec::player(), TargetSpec::player().distinct()])
            .effect(&sequence(&[
                controls_next_turn(target_player(), nth_target_player(1)),
                controls_next_turn(nth_target_player(1), target_player()),
            ]))])],
);

/// "Each opponent may search for up to three lands. They each put one of them onto the
/// battlefield tapped under your control and the rest tapped under their control."
static SPLIT: CardDef = card(
    "Test Split Search",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell().effect(&for_each_player(
            Players::EachOpponent,
            &may(
                that_player(),
                &Effect::Search {
                    player: Players::ThatPlayer,
                    filter: land(),
                    count: Amount::Fixed(3),
                    found: Found::OntoBattlefieldTappedOneUnderYou,
                },
            ),
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static GAIN: CardDef = card(
    "Test Gain",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell().effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// "Exile target instant card from a graveyard. Copy it three times. You may cast the copies."
static COPIES: CardDef = card(
    "Test Copies",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::graveyard_card(Filter::Types(Types::INSTANT)))
            .effect(&sequence(&[
                exile(target()),
                Effect::MayCastUpTo {
                    player: Players::You,
                    cards: those(),
                    terms: &CastTerms::FREE,
                    max: CastBudget::copies(3),
                },
            ]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &FROM_YOU,
    &FROM_ACTIVE,
    &BEAR,
    &OX,
    &FEW,
    &ELK,
    &WOLF,
    &ARTIFACT_LAND,
    &CRUEL,
    &SPLIT,
    &GAIN,
    &COPIES,
]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (2, "Test From You"),
    (2, "Test From Active"),
    (3, "Test Bear"),
    (3, "Test Ox"),
    (2, "Test Few"),
    (3, "Test Elk"),
    (3, "Test Wolf"),
    (3, "Test Artifact Land"),
    (2, "Test Cruel"),
    (1, "Test Split Search"),
    (1, "Test Gain"),
    (1, "Test Copies"),
];

/// On the opponent's turn, with a creature of mine and two of theirs in play, I cast `spell`
/// and it asks its first question.
fn asked(spell: &str) -> (Game, [Slot; 3]) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let bears = [(me, &BEAR), (them, &BEAR), (them, &OX)]
        .map(|(player, card)| g.give(player, card.name, Zone::Battlefield));
    let spell = g.give(me, spell, Zone::Hand);
    g.main(them);
    g.pick(Opt::Pass);
    g.pick(cast(spell));
    g.pass_both();
    assert_eq!(g.current().kind, DecisionKind::YesNo);
    (g, bears)
}

/// The open question, whether to choose a creature, answered yes and then with `creature`.
fn chooses(g: &mut Game, creature: Slot) {
    g.pick(Opt::Yes);
    g.pick_object(creature);
}

#[test]
fn the_controller_chooses_first_on_another_players_turn() {
    let (mut g, _) = asked(FROM_YOU.name);
    assert_eq!(g.current().player, g.me);
    let (mut g, _) = asked(FROM_ACTIVE.name);
    assert_eq!(g.current().player, g.them);
}

#[test]
fn what_both_players_chose_leaves_together() {
    let (mut g, [mine, first, second]) = asked(FROM_YOU.name);
    g.pick(Opt::Yes);
    let d = g.current();
    assert!(object_index(&d, mine).is_none(), "not an opponent's");
    g.pick_object(first);
    assert_eq!(g.s.object(first).zone(), Zone::Battlefield);
    assert_eq!(g.current().player, g.them);
    chooses(&mut g, second);
    let zones = [mine, first, second].map(|slot| g.s.object(slot).zone());
    assert_eq!(zones, [Zone::Battlefield, Zone::Exile, Zone::Exile]);
}

#[test]
fn a_permanent_may_be_chosen_twice() {
    let (mut g, [mine, first, second]) = asked(FROM_YOU.name);
    chooses(&mut g, first);
    chooses(&mut g, first);
    let zones = [mine, first, second].map(|slot| g.s.object(slot).zone());
    assert_eq!(zones, [Zone::Battlefield, Zone::Exile, Zone::Battlefield]);
}

fn zones(g: &Pod, slots: &[crate::target_chosen_by_another::Slot]) -> Vec<Zone> {
    slots.iter().map(|&slot| g.s.object(slot).zone()).collect()
}

/// The caster chooses first and then the others in turn order from the active player, who is
/// neither the caster nor next after them. A permanent already chosen is not offered again, and
/// an artifact land is neither chosen nor destroyed.
#[test]
fn each_chooses_an_unchosen_permanent_from_the_caster_then_the_active_player() {
    let mut g = Pod::of(&CARDS, DECK, 4);
    let a = g.put(Seat::P0, BEAR.name);
    let e = g.put(Seat::P0, WOLF.name);
    let b = g.put(Seat::P1, OX.name);
    let c = g.put(Seat::P2, ELK.name);
    let d_ = g.put(Seat::P3, BEAR.name);
    let land = g.put(Seat::P1, ARTIFACT_LAND.name);
    g.s.board().set_active(Seat::P2);
    g.cast(Seat::P0, FEW.name);
    let mut asked = Vec::new();
    for pick in [b, a, c, d_] {
        let d = g.settle();
        asked.push(d.player);
        assert!(!offered(&d).contains(&land));
        choose_object(&mut g, &d, pick);
    }
    g.settle();
    assert_eq!(asked, [Seat::P0, Seat::P2, Seat::P3, Seat::P1]);
    assert_eq!(zones(&g, &[a, b, c, d_, land]), vec![Zone::Battlefield; 5]);
    assert_eq!(zones(&g, &[e]), [Zone::Graveyard]);
}

/// The caster has nothing to choose and nor do most of the others once the one permanent is
/// taken, so each of them is skipped.
#[test]
fn a_player_with_nothing_left_chooses_nothing() {
    let mut g = Pod::of(&CARDS, DECK, 4);
    let mine = g.put(Seat::P0, BEAR.name);
    g.cast(Seat::P0, FEW.name);
    g.settle();
    assert!(g.s.stack().is_empty());
    assert_eq!(zones(&g, &[mine]), [Zone::Battlefield]);
}

/// Passes and takes the first answer until `player`'s upkeep or later.
fn until_turn_of(g: &mut Pod, player: Seat) {
    for _ in 0..200 {
        let turn = g.s.turn();
        if turn.active() == player && turn.step() == TurnStep::PrecombatMain {
            return;
        }
        g.decide();
        g.answer(Choice(0));
    }
    panic!("no turn of {player:?}");
}

/// P0 casts the test Cruel Entertainment on `first` and `second`.
fn entertain(g: &mut Pod, first: Seat, second: Seat) {
    g.cast(Seat::P0, CRUEL.name);
    let d = g.decide();
    g.pick(&d, Opt::Player(first));
    let d = g.decide();
    if d.kind == DecisionKind::Target {
        g.pick(&d, Opt::Player(second));
    }
}

/// Each of the two controls the other's next turn, and the caster controls neither.
#[test]
fn the_two_targets_control_each_others_next_turn() {
    let mut g = Pod::of(&CARDS, DECK, 4);
    entertain(&mut g, Seat::P1, Seat::P3);
    g.settle();
    until_turn_of(&mut g, Seat::P1);
    assert_eq!(g.s.decider(Seat::P1), Seat::P3);
    until_turn_of(&mut g, Seat::P3);
    assert_eq!(g.s.decider(Seat::P3), Seat::P1);
    assert_eq!(g.s.decider(Seat::P1), Seat::P1);
}

/// With one of the two gone as the spell resolves, nobody controls anybody.
#[test]
fn an_illegal_target_leaves_both_players_their_own_turns() {
    let mut g = Pod::of(&CARDS, DECK, 4);
    entertain(&mut g, Seat::P1, Seat::P3);
    g.concede(Seat::P3);
    g.settle();
    until_turn_of(&mut g, Seat::P1);
    assert_eq!(g.s.decider(Seat::P1), Seat::P1);
}

/// Picks the first object the open decision offers, listed as an option or among its objects.
fn pick_first(g: &mut Game) {
    let d = g.current();
    let first = (0..d.len()).map(|i| Choice(i as u16)).find(|&c| {
        d.candidates.object(c).is_some() || matches!(d.candidates.option(c), Some(Opt::Object(_)))
    });
    g.choose(first.expect("an object is offered"));
}

/// The lands `player` controls, and how many of them are tapped.
fn lands_of(g: &Game, player: Seat) -> (usize, usize) {
    let lands = (g.s.permanents().slots()).filter(|slot| g.s.controller(slot) == player);
    let tapped = lands.filter(|slot| g.s.object(slot).is_tapped());
    (lands.count() as usize, tapped.count() as usize)
}

#[test]
fn one_card_each_opponent_finds_enters_under_your_control() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let spell = g.give(me, SPLIT.name, Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
    assert_eq!(g.current().player, them);
    g.pick(Opt::Yes);
    // Three finds, then the one that goes to me.
    while g.current().kind != DecisionKind::Priority {
        assert_eq!(g.current().player, them);
        pick_first(&mut g);
    }
    assert_eq!(lands_of(&g, me), (1, 1));
    assert_eq!(lands_of(&g, them), (2, 2));
}

#[test]
fn a_card_copied_three_times_may_be_cast_twice() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let gain = g.give(me, GAIN.name, Zone::Graveyard);
    let spell = g.give(me, COPIES.name, Zone::Hand);
    let life = g.s.player(me).life();
    g.pick(cast(spell));
    if g.current().kind != DecisionKind::Priority {
        g.pick_object(gain);
    }
    g.pass_both();
    for _ in 0..2 {
        assert_eq!(g.current().kind, DecisionKind::CastOffer);
        let d = g.current();
        let offer = (0..d.len())
            .filter_map(|i| d.candidates.option(Choice(i as u16)))
            .find(|opt| matches!(opt, Opt::Cast { .. }));
        g.pick(offer.expect("a copy is offered"));
    }
    g.pick(Opt::Pass);
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
    assert_eq!(g.s.player(me).life(), life + 2);
    assert_eq!(g.s.object(gain).zone(), Zone::Exile);
}
