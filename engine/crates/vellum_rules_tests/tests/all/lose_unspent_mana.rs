//! "Each player loses all unspent mana" ([`PlayersEffect::LoseUnspentMana`]), mana that an effect
//! keeps as steps end included. "A player losing unspent mana causes that player to lose that much life"
//! ([`PlayerRules::UNSPENT_MANA_LOSES_LIFE`]), as steps end and to an effect. And "target player
//! activates a mana ability of each land they control. Then that player loses all unspent mana and you
//! add the mana lost this way" ([`PlayersEffect::TakeUnspentMana`]).
//!
//! [`PlayersEffect::LoseUnspentMana`]: vellum_card::PlayersEffect::LoseUnspentMana
//! [`PlayersEffect::TakeUnspentMana`]: vellum_card::PlayersEffect::TakeUnspentMana

use vellum_card::prelude::{
    Ability, AlsoPays, Amount, CardDef, Comparison, Condition, Cost, CostPart, Effect, Face,
    Filter, Governed, ManaColor, ManaCost, ManaGain, ManaRestriction, ManaSet, PlayerRules,
    Players, RuleChange, TargetSpec, Term, Types, When, ZoneSet, activate_mana_ability_of_each,
    add_mana_of_kind, card, each_opponent, each_player, lose_unspent_mana, mana, permanents,
    sequence, take_unspent_mana, tap_and_sacrifice, target_player, you,
};

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::ids::Seat;
use crate::facade::layout::Large;
use crate::facade::state::ZoneKey;
use crate::facade::state::{ManaPool, TurnStep, Zone};
use crate::facade::zone::Place;
use crate::facade::{
    CardTable, DecisionKind, Decklist, GameTable, Opt, Profile, Replay, Scratch, State, Step,
    apply, next,
};
use vellum_kernel::format::Format;

static DRAIN: CardDef = card(
    "Test Drain",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(
            &[Ability::spell().effect(&Effect::Keyword(&lose_unspent_mana(each_player())))],
        )],
);
/// "Each player loses all unspent mana. You add an amount of {C} equal to the mana lost this way."
static CONVERTER: CardDef = card(
    "Test Mana Converter",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&sequence(&[
            Effect::Keyword(&lose_unspent_mana(each_player())),
            add_mana_of_kind(you(), ManaColor::Colorless, Amount::ThatMany),
        ]))])],
);
/// "You don't lose unspent green mana as steps and phases end."
static KEEPER: CardDef = card(
    "Test Mana Keeper",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::keeps_unspent_mana(ManaColor::Green)),
            when: When::AsUsual,
        })])],
);

const SOURCE: Face = Face::EMPTY.types(Types::LAND);

/// "A player losing unspent mana causes that player to lose that much life. {1}, {T}: Each player adds
/// {B}{R}{G}."
static BURNER: CardDef = card(
    "Test Mana Burner",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Player(PlayerRules::UNSPENT_MANA_LOSES_LIFE),
            when: When::AsUsual,
        }),
        Ability::mana_of_then(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            &[
                Term::one(ManaColor::Black),
                Term::one(ManaColor::Red),
                Term::one(ManaColor::Green),
            ],
            &sequence(&[
                Effect::Mana(ManaGain::Product { player: you() }),
                Effect::Mana(ManaGain::Product {
                    player: each_opponent(),
                }),
            ]),
        ),
    ])],
);
/// "Target player activates a mana ability of each land they control. Then that player loses all
/// unspent mana and you add the mana lost this way."
static TAKER: CardDef = card(
    "Test Mana Taker",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                Effect::Keyword(&activate_mana_ability_of_each(
                    target_player(),
                    Filter::Types(Types::LAND),
                )),
                Effect::Keyword(&take_unspent_mana(target_player())),
            ]))])],
);
/// A land with no mana ability.
static BARREN: CardDef = card("Test Barren Land", &[SOURCE]);
/// "If you would lose unspent mana, that mana becomes colorless instead."
static BLEACHER: CardDef = card(
    "Test Mana Bleacher",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::unspent_mana_becomes(ManaColor::Colorless)),
            when: When::AsUsual,
        })])],
);
static BLUE: CardDef = card(
    "Test Blue Source",
    &[SOURCE.abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Blue))])],
);
static BLACK_RED: CardDef = card(
    "Test Black Red Source",
    &[SOURCE.abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
    ])],
);
/// Its one ability costs mana of another source.
static PRICED: CardDef = card(
    "Test Priced Source",
    &[SOURCE.abilities(&[Ability::mana_of(
        Cost::of(mana("{1}"), &[CostPart::TAP]),
        &[Term::one(ManaColor::White), Term::one(ManaColor::Green)],
    )])],
);
/// Another whose one ability costs mana.
static PRICED_TOO: CardDef = card(
    "Test Other Priced Source",
    &[SOURCE.abilities(&[Ability::mana_of(
        Cost::of(mana("{1}"), &[CostPart::TAP]),
        &[Term::one(ManaColor::Red), Term::one(ManaColor::Red)],
    )])],
);
/// One with an ability that costs mana and one that costs none.
static FREE_OR_PRICED: CardDef = card(
    "Test Free Or Priced Source",
    &[SOURCE.abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana_of(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            &[Term::one(ManaColor::White), Term::one(ManaColor::Green)],
        ),
    ])],
);
/// "{T}: Add {C}. {T}, Sacrifice this land: Add {C}{C}."
static BRITTLE: CardDef = card(
    "Test Brittle Source",
    &[SOURCE.abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(tap_and_sacrifice(), ManaSet::of(ManaColor::Colorless, 2)),
    ])],
);
/// "{T}: Add {R}{R}. Activate only if you control two or more lands."
static GUARDED: CardDef = card(
    "Test Guarded Source",
    &[SOURCE.abilities(&[
        Ability::tap_for_mana(ManaSet::of(ManaColor::Red, 2)).only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(2),
        )),
    ])],
);
/// "{T}: Add {G}. Spend this mana only to cast creature spells."
static CREATURES_ONLY: CardDef = card(
    "Test Creature Source",
    &[SOURCE.abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)).spent_only(&ManaRestriction {
            cast: Filter::Types(Types::CREATURE),
            from: ZoneSet::ALL,
            also: AlsoPays::Nothing,
            rider: None,
        }),
    ])],
);
static ARTIFACT_FOR_ONE: CardDef = card(
    "Test One Mana Artifact",
    &[Face::EMPTY.cost(mana("{1}")).types(Types::ARTIFACT)],
);
static CREATURE_FOR_ONE: CardDef = card(
    "Test One Mana Creature",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::CREATURE)
        .power_toughness(1, 1)],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &DRAIN,
    &CONVERTER,
    &KEEPER,
    &BURNER,
    &TAKER,
    &BARREN,
    &BLEACHER,
    &BLUE,
    &BLACK_RED,
    &PRICED,
    &PRICED_TOO,
    &FREE_OR_PRICED,
    &BRITTLE,
    &GUARDED,
    &CREATURES_ONLY,
    &ARTIFACT_FOR_ONE,
    &CREATURE_FOR_ONE,
]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (4, DRAIN.name),
    (4, CONVERTER.name),
    (4, KEEPER.name),
    (4, BURNER.name),
    (4, TAKER.name),
    (4, BARREN.name),
    (4, BLEACHER.name),
    (4, BLUE.name),
    (4, BLACK_RED.name),
    (4, PRICED.name),
    (4, PRICED_TOO.name),
    (4, FREE_OR_PRICED.name),
    (4, BRITTLE.name),
    (4, GUARDED.name),
    (4, CREATURES_ONLY.name),
    (4, ARTIFACT_FOR_ONE.name),
    (4, CREATURE_FOR_ONE.name),
];

fn pool(mana: &[(ManaColor, i32)]) -> ManaPool {
    let mut pool = ManaPool::default();
    for &(color, amount) in mana {
        pool[color] = amount.try_into().unwrap();
    }
    pool
}

fn amounts(g: &Game, player: Seat) -> [i64; 6] {
    (g.s.player(player).mana().amounts()).map(vellum_kernel::Number::to_i64)
}

fn life(g: &Game, player: Seat) -> i64 {
    vellum_kernel::Number::to_i64(g.s.player(player).life())
}

/// Passes priority until the turn is in another step.
fn end_step(g: &mut Game) {
    let step = g.s.turn().step();
    while g.s.turn().step() == step {
        g.pass_both();
    }
}

/// A game in which these permanents are on the battlefield, each for its player.
fn with(mine: &[&CardDef], theirs: &[&CardDef]) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    for (player, cards) in [(me, mine), (them, theirs)] {
        for card in cards {
            g.give(player, card.name, Zone::Battlefield);
        }
    }
    g
}

/// This player casts Test Mana Taker at `target`, and both pass.
fn take(g: &mut Game, target: Seat) {
    let spell = g.give(g.me, TAKER.name, Zone::Hand);
    g.pick(cast(spell));
    if g.current().kind != DecisionKind::Priority {
        g.pick(Opt::Player(target));
    }
    g.pass_both();
}

#[test]
fn both_pools_empty_though_an_effect_keeps_mana_as_steps_end() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    g.give(me, KEEPER.name, Zone::Battlefield);
    let spell = g.give(me, DRAIN.name, Zone::Hand);
    let mut pool = ManaPool::default();
    pool[ManaColor::Green] = 3;
    pool[ManaColor::Colorless] = 1;
    for player in [me, them] {
        g.s.board().set_mana(player, pool);
    }
    g.pick(cast(spell));
    assert_eq!(g.s.player(me).mana()[ManaColor::Green], 3);
    g.pass_both();
    for player in [me, them] {
        assert_eq!(g.s.player(player).mana().amounts(), [0; 6]);
    }
}

/// Two of the same permanent cause one loss of life for each mana, and each player loses their own.
#[test]
fn each_player_loses_life_for_the_mana_a_step_empties() {
    let mut g = with(&[&BURNER, &BURNER], &[]);
    let (me, them) = (g.me, g.them);
    let board = &mut g.s.board();
    board.set_mana(me, pool(&[(ManaColor::Red, 2), (ManaColor::Colorless, 1)]));
    board.set_mana(them, pool(&[(ManaColor::Blue, 1)]));
    end_step(&mut g);
    assert_eq!((life(&g, me), life(&g, them)), (17, 19));
    assert_eq!(amounts(&g, me), [0; 6]);
    end_step(&mut g);
    assert_eq!(
        (life(&g, me), life(&g, them)),
        (17, 19),
        "nothing more is lost"
    );
}

#[test]
fn mana_that_is_kept_costs_no_life() {
    let mut g = with(&[&BURNER, &KEEPER], &[]);
    let me = g.me;
    let held = pool(&[(ManaColor::Green, 2), (ManaColor::Red, 1)]);
    g.s.board().set_mana(me, held);
    end_step(&mut g);
    assert_eq!(life(&g, me), 19);
    assert_eq!(g.s.player(me).mana()[ManaColor::Green], 2);
}

#[test]
fn a_player_with_too_little_life_loses_the_game() {
    let mut g = with(&[&BURNER], &[]);
    let them = g.them;
    g.s.board().set_life(them, 2);
    g.s.board().set_mana(them, pool(&[(ManaColor::Blue, 2)]));
    end_step(&mut g);
    assert!(matches!(
        next(&mut g.s, &g.t, &mut g.x, &mut Replay),
        Step::Over(_)
    ));
}

#[test]
fn mana_lost_to_an_effect_costs_life_though_another_player_adds_it() {
    let mut g = with(&[&BURNER], &[&BLUE, &BLUE]);
    let (me, them) = (g.me, g.them);
    take(&mut g, them);
    assert_eq!((life(&g, me), life(&g, them)), (20, 18));
    assert_eq!(amounts(&g, me), [0, 2, 0, 0, 0, 0]);
    let spell = g.give(me, DRAIN.name, Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
    assert_eq!((life(&g, me), life(&g, them)), (18, 18));
}

/// The ability is a mana ability: its activator pays for a spell with it, and the other player has the
/// same mana, which they then lose.
#[test]
fn each_player_adds_the_mana_of_the_ability() {
    let mut g = with(&[&BURNER, &BLUE], &[]);
    let (me, them) = (g.me, g.them);
    let spell = g.give(me, ARTIFACT_FOR_ONE.name, Zone::Hand);
    g.pick(cast(spell));
    while g.current().kind != DecisionKind::Priority {
        g.choose(crate::facade::Choice(0));
    }
    g.pass_both();
    assert_eq!(g.s.object(spell).zone(), Zone::Battlefield);
    assert!([[0; 6], [0, 0, 1, 1, 1, 0]].contains(&amounts(&g, them)));
}

#[test]
fn every_land_with_one_ability_is_activated_without_a_question() {
    let mut g = with(&[], &[&BLUE, &BLUE, &BARREN, &PRICED]);
    let (me, them) = (g.me, g.them);
    take(&mut g, them);
    assert_eq!(
        g.current().player,
        me,
        "nothing was asked of the other player"
    );
    // Two blue mana, one of which paid for {W}{G}.
    assert_eq!(amounts(&g, me), [1, 1, 0, 0, 1, 0]);
    assert_eq!(amounts(&g, them), [0; 6]);
}

#[test]
fn the_target_chooses_the_ability_of_a_land_with_two() {
    let mut g = with(&[], &[&BLACK_RED, &BLACK_RED, &BLUE]);
    let (me, them) = (g.me, g.them);
    take(&mut g, them);
    for color in [ManaColor::Red, ManaColor::Black] {
        let d = g.current();
        assert_eq!((d.player, d.kind), (them, DecisionKind::ChooseObject));
        let choice = (0..d.len())
            .map(|i| crate::facade::Choice(i as u16))
            .find(|&c| matches!(d.candidates.option(c), Some(Opt::Mana { color: made, .. }) if made == color))
            .expect("mana of each color");
        g.choose(choice);
    }
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(amounts(&g, me), [0, 1, 1, 1, 0, 0]);
}

/// "Note that these may be the same player" (see CR 106.13).
#[test]
fn a_player_may_take_their_own_mana() {
    let mut g = with(&[&BLUE, &BURNER], &[]);
    let me = g.me;
    take(&mut g, me);
    assert_eq!(amounts(&g, me), [0, 1, 0, 0, 0, 0]);
    assert_eq!(life(&g, me), 19);
}

/// A restriction on what the mana is spent on goes with it (see CR 106.13).
#[test]
fn restricted_mana_is_still_restricted_for_the_player_who_takes_it() {
    let mut g = with(&[], &[&CREATURES_ONLY]);
    let (me, them) = (g.me, g.them);
    take(&mut g, them);
    assert_eq!(g.s.player(me).remembered_mana().len(), 1);
    assert!(g.s.player(them).remembered_mana().is_empty());
    let artifact = g.give(me, ARTIFACT_FOR_ONE.name, Zone::Hand);
    let creature = g.give(me, CREATURE_FOR_ONE.name, Zone::Hand);
    let d = g.current();
    assert!(index_of(&d, cast(creature)).is_some());
    assert!(index_of(&d, cast(artifact)).is_none());
}

#[test]
fn a_tapped_land_is_passed_over() {
    let mut g = with(&[], &[&BLUE]);
    let (me, them) = (g.me, g.them);
    let tapped = g.give(them, BLACK_RED.name, Zone::Battlefield);
    g.s.board().set_tapped(tapped, true);
    take(&mut g, them);
    assert_eq!(amounts(&g, me), [0, 1, 0, 0, 0, 0]);
    assert_eq!(g.s.turn().step(), TurnStep::PrecombatMain);
}

/// One mana is there for the first of two lands that each cost {1}, and the mana of that one then pays
/// for the other: the player says which is first.
#[test]
fn the_target_orders_lands_whose_abilities_cost_mana() {
    let mut g = with(&[], &[&PRICED, &PRICED_TOO, &BLUE]);
    let (me, them) = (g.me, g.them);
    take(&mut g, them);
    let d = g.current();
    assert_eq!((d.player, d.kind), (them, DecisionKind::ChooseObject));
    assert_eq!(d.len(), 2);
    while g.current().kind != DecisionKind::Priority {
        g.choose(crate::facade::Choice(0));
    }
    assert_eq!(amounts(&g, me).iter().sum::<i64>(), 3);
}

/// A land sacrificed for its mana can stop the ability of another, so the player says which is first,
/// whichever entered the battlefield first. A land with neither kind of ability is not asked about.
#[test]
fn the_target_orders_a_land_that_is_sacrificed_and_one_with_a_condition() {
    for lands in [[&BRITTLE, &GUARDED], [&GUARDED, &BRITTLE]] {
        for (first, red) in [(GUARDED.name, 2), (BRITTLE.name, 0)] {
            let mut g = with(&[], &lands);
            let (me, them) = (g.me, g.them);
            take(&mut g, them);
            let d = g.current();
            assert_eq!(
                (d.player, d.kind, d.len()),
                (them, DecisionKind::ChooseObject, 2)
            );
            let choice = (0..d.len())
                .map(|i| crate::facade::Choice(i as u16))
                .find(|&c| {
                    let slot = d.candidates.object(c).expect("a land");
                    g.s.definition_name(&g.t, slot) == first
                })
                .expect("each land");
            g.choose(choice);
            // The ability that sacrifices the land is the second.
            assert_eq!(g.current().player, them);
            g.choose(crate::facade::Choice(1));
            assert_eq!(g.current().kind, DecisionKind::Priority);
            assert_eq!(amounts(&g, me), [0, 0, 0, red, 0, 2]);
        }
    }
}

/// The mana of another land can pay for the second ability, so that land is activated first. The
/// question is then between the two abilities of one land.
#[test]
fn the_target_chooses_between_a_free_ability_and_one_that_costs_mana() {
    for (choice, amount) in [(0, 2), (1, 2)] {
        let mut g = with(&[], &[&FREE_OR_PRICED, &BLUE]);
        let (me, them) = (g.me, g.them);
        take(&mut g, them);
        let d = g.current();
        assert_eq!((d.player, d.kind, d.len()), (them, DecisionKind::Mode, 2));
        g.choose(crate::facade::Choice(choice));
        assert_eq!(g.current().kind, DecisionKind::Priority);
        let mana = amounts(&g, me);
        assert_eq!(mana.iter().sum::<i64>(), amount);
        assert_eq!(
            mana[ManaColor::Blue.index()],
            i64::from(mana[ManaColor::White.index()] == 0)
        );
    }
}

/// Mana that becomes colorless "instead" is not lost, as a step ends or to an effect: nobody adds it,
/// and it costs no life.
#[test]
fn mana_that_becomes_another_color_instead_is_not_lost() {
    let mut g = with(&[&BURNER], &[&BLUE, &BLUE, &BLEACHER]);
    let (me, them) = (g.me, g.them);
    take(&mut g, them);
    assert_eq!(amounts(&g, me), [0; 6]);
    assert_eq!(amounts(&g, them), [0, 0, 0, 0, 0, 2]);
    end_step(&mut g);
    assert_eq!(amounts(&g, them), [0, 0, 0, 0, 0, 2]);
    assert_eq!((life(&g, me), life(&g, them)), (20, 20));
}

/// Each of three players loses life for their own mana.
#[test]
fn three_players_each_lose_life_for_their_own_mana() {
    let decks = vec![DECK; 3];
    let sideboards: Vec<&Decklist> = vec![&[]; 3];
    let t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &decks, &sideboards).unwrap();
    let mut s = State::<Large>::deal(&t, 5, Profile::EXACT).unwrap();
    s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
    let library = s.zone(ZoneKey::Of(Seat::P0, Zone::Library));
    for card in [BURNER.name, TAKER.name] {
        let slot = crate::fixture_slots(library)
            .find(|&slot| s.definition_name(&t, slot) == card)
            .unwrap();
        let zone = if card == BURNER.name {
            Zone::Battlefield
        } else {
            Zone::Hand
        };
        let sink = &mut crate::facade::replacement::event::Sink::off();
        s.move_object(sink, slot, zone, Place::Top).unwrap();
    }
    crate::facade::rederive(&mut s, &t).unwrap();
    for (n, player) in Seat::ALL.into_iter().take(3).enumerate() {
        let color = ManaColor::Blue;
        let _ = s
            .add_mana(player, None, color, (n as u32 + 1).into())
            .unwrap();
    }
    let mut x = Scratch::<Large>::new();
    while s.turn().step() == TurnStep::PrecombatMain {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("the game goes on");
        };
        assert_eq!(d.kind, DecisionKind::Priority);
        apply(&mut s, &t, &mut x, &mut Replay, crate::facade::Choice(0));
    }
    let lives: Vec<i64> = (Seat::ALL.into_iter().take(3))
        .map(|player| vellum_kernel::Number::to_i64(s.player(player).life()))
        .collect();
    assert_eq!(lives, [19, 18, 17]);
}

/// The next instruction reads how much mana was lost, what was in each pool before included. Mana that
/// becomes colorless instead isn't lost.
#[test]
fn the_mana_lost_is_counted() {
    for (bleached, added) in [(false, 5), (true, 3)] {
        let mut g = with(
            &[],
            if bleached {
                const { &[&BLEACHER] }
            } else {
                &[]
            },
        );
        let (me, them) = (g.me, g.them);
        let spell = g.give(me, CONVERTER.name, Zone::Hand);
        let board = &mut g.s.board();
        board.set_mana(me, pool(&[(ManaColor::Red, 1), (ManaColor::Green, 2)]));
        board.set_mana(them, pool(&[(ManaColor::Blue, 2)]));
        g.pick(cast(spell));
        g.pass_both();
        assert_eq!(amounts(&g, me), [0, 0, 0, 0, 0, added]);
        assert_eq!(amounts(&g, them)[5], if bleached { 2 } else { 0 });
    }
}
