//! Cumulative upkeep paid with an action (`KeywordEffect::CumulativeUpkeepAction`),
//! `TriggerEvent::LosesCoinFlip`, `TriggerEvent::CumulativeUpkeepPaid`, and
//! `PaidAmount::UpkeepManaSpent`.

use vellum_card::Subject;
use vellum_card::prelude::{
    Ability, Amount, CardDef, ChosenKind, Colors, Cost, CounterKind, Duration, Effect, Face,
    Filter, KeywordEffect, Keywords, LayerSpec, LibraryPosition, ManaColor, ManaCost, ManaSet,
    Modification, Objects, PaidAmount, Players, Prompt, Purpose, Trigger, TriggerEvent, TurnStep,
    Types, UpkeepAction, UpkeepLimit, Zone, add_mana_of_kind, card, choose, choose_cards_among,
    choose_value, destroy, flip_coin, for_each_object, gain_life, lose_life, mana, modify,
    permanents, put_into_library, sequence, this, those, you,
};

use vellum_kernel::format::Format;

use super::LAND;
use super::cast::Game;
use crate::facade::ids::Seat;
use crate::facade::layout::Large;
use crate::facade::state::{State, Zone as StateZone, ZoneKey};
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Opt, Profile, Replay, Scratch,
    Step, apply, next,
};

static ADD_RED: Effect = add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(1));
static BRAID_UPKEEP: Effect =
    Effect::Keyword(&KeywordEffect::CumulativeUpkeepAction(&UpkeepAction {
        each: &ADD_RED,
        limit: UpkeepLimit::None,
    }));
static TEST_BRAID: CardDef = card(
    "Test Braid",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::cumulative_upkeep_action(&BRAID_UPKEEP)])],
);

static WALL_GAIN: Effect = sequence(&[
    choose_value(you(), ChosenKind::Opponent),
    gain_life(Players::Chosen, 1),
]);
static WALL_UPKEEP: Effect =
    Effect::Keyword(&KeywordEffect::CumulativeUpkeepAction(&UpkeepAction {
        each: &WALL_GAIN,
        limit: UpkeepLimit::None,
    }));
static TEST_WALL: CardDef = card(
    "Test Wall",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 8)
        .keywords(Keywords::DEFENDER)
        .abilities(&[Ability::cumulative_upkeep_action(&WALL_UPKEEP)])],
);

static LANDS_NOT_MINE: Objects = permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Not(&Filter::Whose(&Players::You)),
]));
static STEAL: Effect = sequence(&[
    choose(you(), LANDS_NOT_MINE, Prompt::new(Purpose::Choose).most(1)),
    modify(
        those(),
        &[Modification::ControlBy(&Players::You)],
        Duration::Indefinite,
    ),
]);
static HERALD_UPKEEP: Effect =
    Effect::Keyword(&KeywordEffect::CumulativeUpkeepAction(&UpkeepAction {
        each: &STEAL,
        limit: UpkeepLimit::OnceEach(LANDS_NOT_MINE),
    }));
static STOLEN_LAND_OBJECTS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::You),
    Filter::Not(&Filter::OwnedByController),
]));
static STOLEN_COUNT: Amount = Amount::Count(&STOLEN_LAND_OBJECTS);
static HERALD_BONUS: LayerSpec = LayerSpec {
    affected: Objects::This,
    condition: None,
    modifications: &[Modification::plus_pt_by(&STOLEN_COUNT, &STOLEN_COUNT)],
};
static MY_LANDS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::You),
]));
static GIVE_BACK_ONE: Effect = modify(
    Objects::Each,
    &[Modification::ControlBy(&Players::OwnerOf(Objects::Each))],
    Duration::Indefinite,
);
static GIVE_BACK: Effect = for_each_object(MY_LANDS, &GIVE_BACK_ONE);
static TEST_HERALD: CardDef = card(
    "Test Herald",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(2, 4)
        .abilities(&[
            Ability::cumulative_upkeep_action(&HERALD_UPKEEP),
            Ability::static_ability(&HERALD_BONUS),
            Ability::triggered(&Trigger::LEAVES).effect(&GIVE_BACK),
        ])],
);

static FLIP_ONE: Effect = flip_coin(you());
static MINOTAUR_UPKEEP: Effect =
    Effect::Keyword(&KeywordEffect::CumulativeUpkeepAction(&UpkeepAction {
        each: &FLIP_ONE,
        limit: UpkeepLimit::None,
    }));
static WIN_FLIP: Trigger = Trigger::wins_coin_flip(you());
static LOSE_FLIP: Trigger = Trigger::loses_coin_flip(you());
static GAIN_ONE: Effect = gain_life(you(), 1);
static LOSE_ONE: Effect = lose_life(you(), 1);
static TEST_MINOTAUR: CardDef = card(
    "Test Minotaur",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(3, 3)
        .abilities(&[
            Ability::cumulative_upkeep_action(&MINOTAUR_UPKEEP),
            Ability::triggered(&WIN_FLIP).effect(&GAIN_ONE),
            Ability::triggered(&LOSE_FLIP).effect(&LOSE_ONE),
        ])],
);

static FALLEN_PAID: Trigger = Trigger::of(TriggerEvent::CumulativeUpkeepPaid, Subject::This);
static FALLEN_PUMP: Effect = modify(
    this(),
    &[Modification::plus_pt_by(
        &Amount::Paid(PaidAmount::UpkeepManaSpent(
            Colors::BLACK.union(Colors::RED),
        )),
        &Amount::Fixed(0),
    )],
    Duration::EndOfTurn,
);
static TEST_FALLEN: CardDef = card(
    "Test Fallen",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(3, 5)
        .abilities(&[
            Ability::cumulative_upkeep(Cost::mana(mana("{1}"))),
            Ability::triggered(&FALLEN_PAID).effect(&FALLEN_PUMP),
        ])],
);

static YOU_PAID: Trigger =
    Trigger::of(TriggerEvent::CumulativeUpkeepPaid, Subject::This).whose(you());
static GAIN_TEN: Effect = gain_life(you(), 10);
static TEST_TOLL: CardDef = card(
    "Test Toll",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::cumulative_upkeep_action(&BRAID_UPKEEP),
            Ability::triggered(&YOU_PAID).effect(&GAIN_ONE),
            Ability::triggered(&FALLEN_PAID).effect(&GAIN_TEN),
        ])],
);

static ALL_GY: Objects = Objects::InZoneOf {
    zone: Zone::Graveyard,
    players: &Players::EachPlayer,
    filter: Filter::Any,
};
static BOTTOM_TWO: Effect = sequence(&[
    choose_cards_among(you(), ALL_GY, 2),
    put_into_library(those(), LibraryPosition::BottomAnyOrder),
]);
static GRUNT_UPKEEP: Effect =
    Effect::Keyword(&KeywordEffect::CumulativeUpkeepAction(&UpkeepAction {
        each: &BOTTOM_TWO,
        limit: UpkeepLimit::CardsOfOneGraveyard(2),
    }));
static TEST_GRUNT: CardDef = card(
    "Test Grunt",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(4, 4)
        .abilities(&[Ability::cumulative_upkeep_action(&GRUNT_UPKEEP)])],
);

static SWAMP: CardDef = card(
    "Test Swamp",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Black))])],
);

static DESTROY_THIS: Effect = destroy(permanents(Filter::Types(Types::CREATURE)));
static WRATH: CardDef = card(
    "Test Wrath",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&DESTROY_THIS)])],
);

static SHOCK: CardDef = card(
    "Test Shock",
    &[Face::EMPTY
        .cost(mana("{R}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&lose_life(Players::EachOpponent, 2))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &SWAMP,
    &SHOCK,
    &TEST_BRAID,
    &TEST_WALL,
    &TEST_HERALD,
    &TEST_MINOTAUR,
    &TEST_FALLEN,
    &TEST_TOLL,
    &TEST_GRUNT,
    &WRATH,
]);

const DECK: &Decklist = &[
    (10, "Test Land"),
    (4, "Test Swamp"),
    (2, "Test Shock"),
    (1, "Test Braid"),
    (1, "Test Wall"),
    (1, "Test Herald"),
    (1, "Test Minotaur"),
    (1, "Test Fallen"),
    (1, "Test Toll"),
    (1, "Test Grunt"),
    (1, "Test Wrath"),
];

fn next_yes_no(g: &mut Game, purpose: Purpose) -> Option<Decision> {
    let start = g.s.turn().number();
    for _ in 0..120 {
        let d = g.decide();
        if d.kind == DecisionKind::YesNo && d.prompt.purpose == purpose {
            return Some(d);
        }
        if g.s.turn().number() > start + 2 {
            return None;
        }
        g.choose(Choice(0));
    }
    None
}

#[test]
fn braid_of_fire_adds_red_during_upkeep_and_empties_at_step_end() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    g.give(me, "Test Braid", StateZone::Battlefield);
    let shock = g.give(me, "Test Shock", StateZone::Hand);

    let d = next_yes_no(&mut g, Purpose::May).expect("may pay Braid");
    assert_eq!(d.player, me);
    g.pick(Opt::Yes);

    // During upkeep, the {R} is in the mana pool and can cast an instant with no lands.
    let d = g.decide();
    assert_eq!(
        (d.kind, g.s.turn().step()),
        (DecisionKind::Priority, TurnStep::Upkeep)
    );
    assert_eq!(g.s.player(me).mana().amounts()[ManaColor::Red.index()], 1);
    g.pick(super::cast::cast(shock));
    g.pass_both();
    assert_eq!(g.s.player(them).life(), 18);

    // Next upkeep: 2 age counters add {R}{R}; passing out of upkeep empties the pool.
    let _ = next_yes_no(&mut g, Purpose::May).expect("may pay Braid turn 2");
    g.pick(Opt::Yes);
    g.decide();
    assert_eq!(g.s.turn().step(), TurnStep::PrecombatMain);
    assert_eq!(g.s.player(me).mana().amounts()[ManaColor::Red.index()], 0);
}

#[test]
fn wall_of_shards_with_three_opponents_asks_once_for_each_counter() {
    let decks = [DECK; 4];
    let sideboards: [&Decklist; 4] = [&[]; 4];
    let t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &decks, &sideboards).unwrap();
    let mut s = State::<Large>::deal(&t, 4, Profile::EXACT).unwrap();
    s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);

    let cards = s.zone(ZoneKey::Of(Seat::P0, StateZone::Library));
    let wall = crate::fixture_slots(cards)
        .find(|&slot| s.definition_name(&t, slot) == "Test Wall")
        .unwrap();
    s.board().place(wall, StateZone::Battlefield).unwrap();
    s.board().set_counters(wall, CounterKind::Age, 2).unwrap();
    crate::facade::rederive(&mut s, &t).unwrap();

    let mut x = Scratch::recording();
    let mut chosen_opponents = std::collections::VecDeque::from([Seat::P1, Seat::P2, Seat::P3]);
    let mut asks = 0;
    for _ in 0..400 {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("game ended");
        };
        if d.kind == DecisionKind::YesNo && d.prompt.purpose == Purpose::May {
            let choice = (0..d.len())
                .map(Choice::at)
                .find(|&c| d.candidates.option(c) == Some(Opt::Yes))
                .unwrap();
            apply(&mut s, &t, &mut x, &mut Replay, choice);
        } else if d.prompt.purpose == Purpose::ChoosePlayer {
            asks += 1;
            let want = chosen_opponents.pop_front().unwrap();
            let choice = (0..d.len())
                .map(Choice::at)
                .find(|&c| d.candidates.option(c) == Some(Opt::Player(want)))
                .unwrap();
            apply(&mut s, &t, &mut x, &mut Replay, choice);
        } else {
            let choice = (0..d.len())
                .map(Choice::at)
                .find(|&c| d.candidates.option(c) == Some(Opt::Pass))
                .unwrap_or(Choice::at(0));
            apply(&mut s, &t, &mut x, &mut Replay, choice);
            if asks == 3 && s.stack().is_empty() {
                break;
            }
        }
    }
    assert_eq!(asks, 3);
    assert_eq!(s.player(Seat::P1).life(), 21);
    assert_eq!(s.player(Seat::P2).life(), 21);
    assert_eq!(s.player(Seat::P3).life(), 21);
}

#[test]
fn herald_of_leshrac_steals_indefinitely_and_returns_lands_when_leaving() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let herald = g.give(me, "Test Herald", StateZone::Battlefield);
    let their_land = g.give(them, "Test Land", StateZone::Battlefield);

    let d = next_yes_no(&mut g, Purpose::May).expect("may pay Herald");
    assert_eq!(d.player, me);
    g.pick(Opt::Yes);
    // Only one unowned land exists, so it is stolen automatically.
    assert_eq!(g.s.controller(their_land), me);
    // Herald gets +1/+1 for the one stolen land (2/4 -> 3/5).
    assert_eq!(g.s.power(&g.t, herald), 3);
    assert_eq!(g.s.toughness(&g.t, herald), 5);

    // Move to main phase: control lasts indefinitely.
    g.at(me, TurnStep::PrecombatMain);
    assert_eq!(g.s.controller(their_land), me);

    // Destroy Herald: its leaves trigger returns the land to its owner.
    let wrath = g.give(me, "Test Wrath", StateZone::Hand);
    g.pick(super::cast::cast(wrath));
    g.pass_both();
    g.pass_both();
    assert_eq!(g.s.controller(their_land), them);
}

#[test]
fn coin_flip_upkeep_flips_three_coins_and_triggers_wins_and_loses() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let minotaur = g.give(me, "Test Minotaur", StateZone::Battlefield);
    g.s.board()
        .set_counters(minotaur, CounterKind::Age, 2)
        .unwrap();

    let start_life = g.s.player(me).life();
    let d = next_yes_no(&mut g, Purpose::May).expect("may pay Minotaur");
    assert_eq!(d.player, me);
    g.pick(Opt::Yes);

    // Put any pending coin-flip triggers on the stack and resolve them.
    for _ in 0..30 {
        let d = g.decide();
        if d.kind == DecisionKind::Priority && g.s.stack().is_empty() {
            break;
        }
        g.choose(Choice(0));
    }
    // Each of the 3 flips triggered either WinsCoinFlip (+1) or LosesCoinFlip (-1),
    // so the net life change after 3 flips must be +/-1 or +/-3 (never 0 or +/-2).
    let diff = (g.s.player(me).life() - start_life).abs();
    assert!(
        diff == 1 || diff == 3,
        "expected 3 flips of +/-1, got diff {diff}"
    );
}

#[test]
fn balduvian_fallen_counts_black_or_red_and_declining_does_not_trigger() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let fallen = g.give(me, "Test Fallen", StateZone::Battlefield);
    g.give(me, "Test Swamp", StateZone::Battlefield);
    g.give(me, "Test Swamp", StateZone::Battlefield);

    let d = next_yes_no(&mut g, Purpose::UnlessPays).expect("pay Fallen");
    assert_eq!(d.player, me);
    g.pick(Opt::Yes);
    // Resolve the CumulativeUpkeepPaid trigger.
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
    assert_eq!(g.s.power(&g.t, fallen), 4);
    assert_eq!(g.s.toughness(&g.t, fallen), 5);

    // Next upkeep: decline to pay {2} -> sacrificed and trigger does NOT fire.
    let d = next_yes_no(&mut g, Purpose::UnlessPays).expect("decline Fallen");
    assert_eq!(d.player, me);
    g.pick(Opt::No);
    assert_eq!(g.s.object(fallen).zone(), StateZone::Graveyard);
    assert!(g.s.stack().is_empty());
}

#[test]
fn you_pay_triggers_only_for_the_player_who_paid() {
    // Life gained by the permanent's controller: 1 from "whenever you pay", 10 from "is paid".
    for (stolen, gained) in [(false, 11), (true, 10)] {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        let (me, them) = (g.me, g.them);
        let toll = g.give(me, "Test Toll", StateZone::Battlefield);
        let d = next_yes_no(&mut g, Purpose::May).expect("may pay Toll");
        assert_eq!(d.player, me);
        let controller = if stolen { them } else { me };
        // The upkeep ability is still `me`'s to pay after the permanent changes hands.
        g.s.board().set_controller(toll, controller);
        crate::facade::rederive(&mut g.s, &g.t).unwrap();
        let before = g.s.player(controller).life();
        g.pick(Opt::Yes);
        for _ in 0..30 {
            let d = g.decide();
            if d.kind == DecisionKind::Priority && g.s.stack().is_empty() {
                break;
            }
            g.choose(Choice(0));
        }
        assert_eq!(g.s.player(controller).life() - before, gained);
    }
}

#[test]
fn jotun_grunt_fixes_graveyard_on_first_card_picked() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    g.give(me, "Test Grunt", StateZone::Battlefield);
    // Distinct card names so interchangeable-candidate collapsing does not merge them.
    let my1 = g.give(me, "Test Land", StateZone::Graveyard);
    let my2 = g.give(me, "Test Swamp", StateZone::Graveyard);
    let my3 = g.give(me, "Test Shock", StateZone::Graveyard);
    let their1 = g.give(them, "Test Braid", StateZone::Graveyard);
    let their2 = g.give(them, "Test Wall", StateZone::Graveyard);

    let _ = next_yes_no(&mut g, Purpose::May).expect("may pay Grunt");
    g.pick(Opt::Yes);

    // First pick offers cards from both graveyards (both have >= 2 cards).
    let d = g.decide();
    assert_eq!(d.prompt.purpose, Purpose::Choose);
    let has = |d: &Decision, slot| {
        (0..d.len())
            .map(Choice::at)
            .any(|c| d.candidates.object(c) == Some(slot))
    };
    assert!(has(&d, my1));
    assert!(has(&d, their1));
    g.pick_object(my1);

    // Second pick is restricted to my graveyard alone (my2 and my3, not their1/their2).
    let d = g.decide();
    assert_eq!(d.prompt.purpose, Purpose::Choose);
    assert!(has(&d, my2));
    assert!(has(&d, my3));
    assert!(!has(&d, their1));
    assert!(!has(&d, their2));
    g.pick_object(my2);
}
