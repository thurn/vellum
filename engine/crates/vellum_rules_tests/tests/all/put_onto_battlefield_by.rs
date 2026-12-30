//! "Whenever a player puts [a permanent] onto the battlefield"
//! (`TriggerEvent::PutOntoBattlefieldBy`), with test-only cards: who that player is for a land
//! played, a permanent spell, a token and an effect, whoever controls the permanent.

use vellum_card::effect::build::{return_to_battlefield, sacrifice_chosen};
use vellum_card::prelude::{
    Ability, CardDef, Cost, Effect, Face, Filter, Objects, Players, Types, card, each_opponent,
    lose_life, that_player,
};
use vellum_card::trigger::{Subject, Trigger, TriggerEvent};
use vellum_card::{Amount, Arrival, Colors, Zone as CardZone};
use vellum_kernel::Number as _;
use vellum_kernel::format::Format;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::{FaceAbility, FaceIx, Subtype, SubtypeWords, Subtypes};
use crate::facade::game;
use crate::facade::ids::Seat;
use crate::facade::resolution::Resolution;
use crate::facade::state::{AbilityRef, StackEntry, StackItem, TurnStep, Zone, ZoneKey};
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, GameTable, Large, Opt, Profile, Replay, Scratch,
    State, Step, apply, next,
};

/// "Whenever a player puts a permanent onto the battlefield, that player loses 1 life."
static WATCHER: CardDef = card(
    "Test Watcher",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(&Trigger::of(
            TriggerEvent::PutOntoBattlefieldBy,
            Subject::A(Filter::Any),
        ))
        .effect(&lose_life(that_player(), 1))])],
);

const ISLAND_OR_BLUE: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Island),
    Filter::Colors(Colors::BLUE),
]);

const SWAMP_OR_BLACK: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Swamp),
    Filter::Colors(Colors::BLACK),
]);

static WRATH: CardDef = card(
    "Test Wrath",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&Trigger::of(
                TriggerEvent::PutOntoBattlefieldBy,
                Subject::A(ISLAND_OR_BLUE),
            ))
            .effect(&sacrifice_chosen(that_player(), ISLAND_OR_BLUE, 1)),
            Ability::triggered(&Trigger::of(
                TriggerEvent::PutOntoBattlefieldBy,
                Subject::A(SWAMP_OR_BLACK),
            ))
            .effect(&sacrifice_chosen(that_player(), SWAMP_OR_BLACK, 1)),
        ])],
);

/// A land that is an Island and a Swamp.
static SEA: CardDef = card(
    "Test Sea",
    &[Face {
        types: Types::LAND,
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Island, Subtype::Swamp])),
        ..Face::EMPTY
    }],
);

static GRUNT: CardDef = card(
    "Test Grunt",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)],
);

static MINION: CardDef = card(
    "Test Minion",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(1, 1)],
);

static MAKE: Effect = Effect::CreateTokens {
    player: Players::You,
    token: &MINION,
    count: Amount::Fixed(2),
    arrival: Arrival::NONE,
};

static GIFT: Effect = Effect::CreateTokens {
    player: each_opponent(),
    token: &MINION,
    count: Amount::Fixed(1),
    arrival: Arrival::NONE,
};

const DEAD: Objects = Objects::All {
    zone: CardZone::Graveyard,
    filter: Filter::Types(Types::CREATURE),
};

/// "Return all creature cards from all graveyards to the battlefield under their owners'
/// control."
static RAISE: Effect = return_to_battlefield(DEAD);

/// "Each player returns all creature cards from their graveyard to the battlefield."
static EACH_RAISES: Effect = Effect::OwnersPut(&RAISE);

const fn sorcery(abilities: &'static [Ability]) -> Face {
    Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(abilities)
}

static MAKES: CardDef = CardDef {
    tokens: &[&MINION],
    ..card("Test Makes", &[sorcery(&[Ability::spell().effect(&MAKE)])])
};
static GIFTS: CardDef = CardDef {
    tokens: &[&MINION],
    ..card("Test Gifts", &[sorcery(&[Ability::spell().effect(&GIFT)])])
};
static RAISES: CardDef = card(
    "Test Raises",
    &[sorcery(&[Ability::spell().effect(&RAISE)])],
);
static EACH: CardDef = card(
    "Test Each",
    &[sorcery(&[Ability::spell().effect(&EACH_RAISES)])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &WATCHER, &WRATH, &SEA, &GRUNT, &MAKES, &GIFTS, &RAISES, &EACH,
]);

const DECK: &Decklist = &[
    (30, "Test Land"),
    (1, "Test Watcher"),
    (1, "Test Wrath"),
    (3, "Test Sea"),
    (3, "Test Grunt"),
    (1, "Test Makes"),
    (1, "Test Gifts"),
    (1, "Test Raises"),
    (1, "Test Each"),
];

/// A game with the watcher on the starting player's battlefield.
fn watched() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    g.give(me, "Test Watcher", Zone::Battlefield);
    g
}

/// Resolves the stack and everything it triggers, taking the first answer to each question.
fn drain(g: &mut Game) {
    loop {
        let d = g.decide();
        if d.kind == DecisionKind::Priority && g.s.stack().is_empty() {
            return;
        }
        g.choose(Choice(0));
    }
}

fn play(g: &mut Game, spell: &str) {
    let me = g.me;
    let slot = g.give(me, spell, Zone::Hand);
    g.pick(cast(slot));
    drain(g);
}

fn lives(g: &Game) -> (i64, i64) {
    (
        g.s.player(g.me).life().to_i64(),
        g.s.player(g.them).life().to_i64(),
    )
}

#[test]
fn a_land_played_and_a_permanent_spell_are_put_there_by_their_player() {
    let mut g = watched();
    let me = g.me;
    let land = g.give(me, "Test Land", Zone::Hand);
    // In hand before the land resolves its trigger, so that priority stays with this player.
    let grunt = g.give(me, "Test Grunt", Zone::Hand);
    g.pick(Opt::PlayLand(land));
    drain(&mut g);
    assert_eq!(lives(&g), (19, 20));
    g.pick(cast(grunt));
    drain(&mut g);
    assert_eq!(lives(&g), (18, 20));
}

#[test]
fn each_token_is_put_there_by_its_creator() {
    let mut g = watched();
    let gifts = g.give(g.me, "Test Gifts", Zone::Hand);
    play(&mut g, "Test Makes");
    assert_eq!(lives(&g), (18, 20));
    g.pick(cast(gifts));
    drain(&mut g);
    assert_eq!(lives(&g), (18, 19));
}

#[test]
fn an_effect_puts_a_card_under_an_opponents_control_for_its_controller() {
    let mut g = watched();
    let them = g.them;
    g.give(them, "Test Grunt", Zone::Graveyard);
    play(&mut g, "Test Raises");
    assert_eq!(lives(&g), (19, 20));
}

#[test]
fn each_player_putting_their_own_is_the_one_named() {
    let mut g = watched();
    let (me, them) = (g.me, g.them);
    g.give(me, "Test Grunt", Zone::Graveyard);
    g.give(them, "Test Grunt", Zone::Graveyard);
    play(&mut g, "Test Each");
    assert_eq!(lives(&g), (19, 19));
}

/// The new permanent matches both abilities, and is all there is to sacrifice.
#[test]
fn a_permanent_of_both_kinds_triggers_both_and_may_be_sacrificed() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    g.give(me, "Test Wrath", Zone::Battlefield);
    let sea = g.give(me, "Test Sea", Zone::Hand);
    g.pick(Opt::PlayLand(sea));
    drain(&mut g);
    assert_eq!(g.s.object(sea).zone(), Zone::Graveyard);
}

#[test]
fn both_abilities_each_take_a_permanent() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    g.give(me, "Test Wrath", Zone::Battlefield);
    let first = g.give(me, "Test Sea", Zone::Battlefield);
    let second = g.give(me, "Test Sea", Zone::Hand);
    g.pick(Opt::PlayLand(second));
    drain(&mut g);
    assert_eq!(g.s.object(first).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(second).zone(), Zone::Graveyard);
}

/// With three players, only the one who puts a permanent there is "that player": each opponent
/// for the token they create, and the effect's controller for the cards it returns to them.
#[test]
fn with_three_players_that_player_is_the_one_who_put_it_there() {
    static GIVES: Ability = Ability::activated(Cost::NONE).effect(&GIFT);
    static RETURNS: Ability = Ability::activated(Cost::NONE).effect(&RAISE);
    let seats = [Seat::P0, Seat::P1, Seat::P2];
    let t = GameTable::for_seats(
        Format::CONSTRUCTED,
        &CARDS,
        &[DECK; 3],
        &[&[] as &Decklist; 3],
    )
    .unwrap();
    let mut s = State::<Large>::deal(&t, 3, Profile::EXACT).unwrap();
    s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
    let mut x = Scratch::<Large>::recording();
    let put = |s: &mut State<Large>, owner: Seat, name: &str, zone: Zone| {
        let cards =
            s.zone(ZoneKey::Of(owner, Zone::Library)) | s.zone(ZoneKey::Of(owner, Zone::Hand));
        let slot = (crate::fixture_slots(cards))
            .find(|&slot| s.definition_name(&t, slot) == name)
            .expect("a card of that name");
        s.board().place(slot, zone).unwrap();
        crate::facade::rederive(s, &t).unwrap();
        slot
    };
    let source = put(&mut s, Seat::P0, "Test Watcher", Zone::Battlefield);
    put(&mut s, Seat::P1, "Test Grunt", Zone::Graveyard);
    put(&mut s, Seat::P2, "Test Grunt", Zone::Graveyard);

    for (ability, lives) in [(&GIVES, [20, 19, 19]), (&RETURNS, [18, 19, 19])] {
        let source = s.object_ref(source);
        let entry = StackEntry::<Large>::new(StackItem::Activated {
            of: AbilityRef {
                source: Some(source),
                card: s.copiable(source.slot).record(&t).0,
                face: FaceIx::default(),
                ability: FaceAbility::own(0),
                controller: Seat::P0.into(),
            },
            modes: vellum_card::ModePicks::default(),
            paid: None,
        });
        let legal = crate::facade::stack::resolve::legal_targets(&s, &t, &entry, ability);
        let mut resolution = Resolution::new(entry, ability, legal, None);
        let mut run = game::Game::new(&mut s, &t, &mut x.events);
        let flow = crate::facade::interpret::resolve(&mut run, &mut resolution);
        assert_eq!(crate::facade::interpret::finish(&mut run, flow), Ok(false));
        loop {
            let d = match next(&mut s, &t, &mut x, &mut Replay) {
                Step::Decide(d) => d,
                Step::Over(o) => panic!("the game ended: {o:?}"),
            };
            if d.kind == DecisionKind::Priority && s.stack().is_empty() {
                break;
            }
            apply(&mut s, &t, &mut x, &mut Replay, Choice(0));
        }
        let now = seats.map(|p| s.player(p).life().to_i64());
        assert_eq!(now, lives);
    }
}
