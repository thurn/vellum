//! Grouped simultaneous trigger tests: `OpponentsLostLifeTogether` and
//! `CombatDamageToPlayersTogether` across zero, simultaneous, and distinct events (including
//! three-player games and `do_only_once_each_turn` decline semantics).

use vellum_card::effect::build::{gain_life, may, you};
use vellum_card::prelude::card;
use vellum_card::{
    Ability, Amount, CardDef, Effect, Face, Filter, Keywords, ManaCost, Players, Trigger, Types,
};
use vellum_kernel::format::Format;

use crate::facade::ids::Seat;
use crate::facade::state::{TurnStep, Zone, ZoneKey};
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, GameTable, Large, Layout, Opt, Profile, Replay,
    Scratch, State, Step, apply, next,
};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};

static YOUR_CREATURES: Filter =
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]);

static WATCH_LIFE: CardDef = card(
    "Watch Life",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(
            &[Ability::triggered(&Trigger::opponents_lost_life_together())
                .effect(&gain_life(you(), 1))],
        )],
);

static WATCH_LIFE_MAY_ONCE: CardDef = card(
    "Watch Life May Once",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(
            &[Ability::triggered(&Trigger::opponents_lost_life_together())
                .effect(&may(you(), &gain_life(you(), 3)))
                .do_only_once_each_turn()],
        )],
);

static WATCH_COMBAT: CardDef = card(
    "Watch Combat",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&Trigger::combat_damage_to_players_together(
                Players::EachPlayer,
                &YOUR_CREATURES,
            ))
            .effect(&gain_life(you(), 1)),
        ])],
);

static LOSE_OPPONENTS: CardDef = card(
    "Lose Opponents",
    &[FREE
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&Effect::LoseLife {
            player: Players::EachOpponent,
            amount: Amount::Fixed(2),
        })])],
);

static SELF_LOSS_SORCERY: CardDef = card(
    "Self Loss",
    &[FREE
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&Effect::LoseLife {
            player: Players::You,
            amount: Amount::Fixed(2),
        })])],
);

static LOSE_ZERO: CardDef = card(
    "Lose Zero",
    &[FREE
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&Effect::LoseLife {
            player: Players::EachOpponent,
            amount: Amount::Fixed(0),
        })])],
);

static TWO_TWO: CardDef = card(
    "Two Two",
    &[FREE.types(Types::CREATURE).power_toughness(2, 2)],
);

static FIRST_STRIKER: CardDef = card(
    "First Striker",
    &[FREE
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .keywords(Keywords::FIRST_STRIKE)],
);

static CARDS: CardTable = CardTable::new(&[
    &WATCH_LIFE,
    &WATCH_LIFE_MAY_ONCE,
    &WATCH_COMBAT,
    &LOSE_OPPONENTS,
    &SELF_LOSS_SORCERY,
    &LOSE_ZERO,
    &TWO_TWO,
    &FIRST_STRIKER,
]);

const DECK: &Decklist = &[
    (1, WATCH_LIFE.name),
    (1, WATCH_LIFE_MAY_ONCE.name),
    (1, WATCH_COMBAT.name),
    (4, LOSE_OPPONENTS.name),
    (2, SELF_LOSS_SORCERY.name),
    (2, LOSE_ZERO.name),
    (3, TWO_TWO.name),
    (2, FIRST_STRIKER.name),
];

fn deal_seats<const N: usize>() -> (GameTable, State<Large>) {
    let decks = [DECK; N];
    let sideboards: [&Decklist; N] = [&[]; N];
    let t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &decks, &sideboards).unwrap();
    let s = State::<Large>::deal(&t, 3, Profile::EXACT).unwrap();
    (t, s)
}

fn put(
    s: &mut State<Large>,
    t: &GameTable,
    owner: Seat,
    name: &str,
    zone: Zone,
) -> <Large as Layout>::Slot {
    let cards = s.zone(ZoneKey::Of(owner, Zone::Library)) | s.zone(ZoneKey::Of(owner, Zone::Hand));
    let slot = crate::fixture_slots(cards)
        .find(|&slot| s.definition_name(t, slot) == name && s.object(slot).zone() != zone)
        .expect("card in library or hand");
    s.board().place(slot, zone).unwrap();
    if zone == Zone::Battlefield {
        s.board().set_sick(slot, false);
    }
    crate::facade::rederive(s, t).unwrap();
    slot
}

fn pass_until_stack_empty(s: &mut State<Large>, t: &GameTable, x: &mut Scratch<Large>) {
    for _ in 0..80 {
        let Step::Decide(d) = next(s, t, x, &mut Replay) else {
            panic!("game ended");
        };
        if s.stack().is_empty() && d.kind == DecisionKind::Priority && d.player == Seat::P0 {
            return;
        }
        let pass = (0..d.len())
            .map(Choice::at)
            .find(|&c| {
                d.candidates
                    .option(c)
                    .is_some_and(|o| matches!(o, Opt::Pass | Opt::Done))
            })
            .unwrap_or(Choice::at(0));
        apply(s, t, x, &mut Replay, pass);
    }
    panic!("stack did not empty");
}

fn cast_from_hand(
    s: &mut State<Large>,
    t: &GameTable,
    x: &mut Scratch<Large>,
    slot: <Large as Layout>::Slot,
) {
    let Step::Decide(d) = next(s, t, x, &mut Replay) else {
        panic!("game ended");
    };
    let c = (0..d.len())
        .map(Choice::at)
        .find(|&c| {
            d.candidates
                .option(c)
                .is_some_and(|o| matches!(o, Opt::Cast { slot: sl, .. } if sl == slot))
        })
        .expect("cast option");
    apply(s, t, x, &mut Replay, c);
    pass_until_stack_empty(s, t, x);
}

#[test]
fn opponents_lost_life_together_zero_simultaneous_and_distinct() {
    let (t, mut s) = deal_seats::<3>();
    s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
    put(&mut s, &t, Seat::P0, WATCH_LIFE.name, Zone::Battlefield);
    let self_loss = put(&mut s, &t, Seat::P0, SELF_LOSS_SORCERY.name, Zone::Hand);
    let lose_zero = put(&mut s, &t, Seat::P0, LOSE_ZERO.name, Zone::Hand);
    let lose_1 = put(&mut s, &t, Seat::P0, LOSE_OPPONENTS.name, Zone::Hand);
    let lose_2 = put(&mut s, &t, Seat::P0, LOSE_OPPONENTS.name, Zone::Hand);
    let mut x = Scratch::recording();
    let start_life = s.player(Seat::P0).life();

    // Zero event: P0 loses life, and opponents lose 0 life.
    cast_from_hand(&mut s, &t, &mut x, self_loss);
    assert_eq!(s.player(Seat::P0).life(), start_life - 2);
    cast_from_hand(&mut s, &t, &mut x, lose_zero);
    assert_eq!(s.player(Seat::P0).life(), start_life - 2);

    // Simultaneous event: both P1 and P2 lose 2 life in one spell -> triggers ONCE (+1).
    let before_1 = s.player(Seat::P0).life();
    cast_from_hand(&mut s, &t, &mut x, lose_1);
    assert_eq!(s.player(Seat::P1).life(), start_life - 2);
    assert_eq!(s.player(Seat::P2).life(), start_life - 2);
    assert_eq!(
        s.player(Seat::P0).life() - before_1,
        1,
        "expected a single grouped trigger for two simultaneous opponents"
    );

    // Distinct second event: triggers a second time (+1 again).
    let before_2 = s.player(Seat::P0).life();
    cast_from_hand(&mut s, &t, &mut x, lose_2);
    assert_eq!(s.player(Seat::P0).life() - before_2, 1);
}

#[test]
fn opponents_lost_life_together_decline_does_not_consume_once_per_turn() {
    let (t, mut s) = deal_seats::<2>();
    s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
    put(
        &mut s,
        &t,
        Seat::P0,
        WATCH_LIFE_MAY_ONCE.name,
        Zone::Battlefield,
    );
    let lose_1 = put(&mut s, &t, Seat::P0, LOSE_OPPONENTS.name, Zone::Hand);
    let lose_2 = put(&mut s, &t, Seat::P0, LOSE_OPPONENTS.name, Zone::Hand);
    let lose_3 = put(&mut s, &t, Seat::P0, LOSE_OPPONENTS.name, Zone::Hand);
    let mut x = Scratch::recording();

    let cast_and_may = |s: &mut State<Large>, x: &mut Scratch<Large>, slot, take: Option<bool>| {
        let Step::Decide(d) = next(s, &t, x, &mut Replay) else {
            panic!("game ended");
        };
        let c = (0..d.len())
            .map(Choice::at)
            .find(|&c| {
                d.candidates
                    .option(c)
                    .is_some_and(|o| matches!(o, Opt::Cast { slot: sl, .. } if sl == slot))
            })
            .expect("cast option");
        apply(s, &t, x, &mut Replay, c);
        let mut saw_may = false;
        for _ in 0..80 {
            let Step::Decide(d) = next(s, &t, x, &mut Replay) else {
                panic!("game ended");
            };
            if s.stack().is_empty() && d.kind == DecisionKind::Priority && d.player == Seat::P0 {
                break;
            }
            if d.candidates
                .option(Choice::at(0))
                .is_some_and(|o| matches!(o, Opt::Yes | Opt::No))
            {
                saw_may = true;
                let want = if take.expect("unexpected yes/no") {
                    Opt::Yes
                } else {
                    Opt::No
                };
                let c = (0..d.len())
                    .map(Choice::at)
                    .find(|&c| d.candidates.option(c) == Some(want))
                    .expect("yes/no option");
                apply(s, &t, x, &mut Replay, c);
            } else {
                let pass = (0..d.len())
                    .map(Choice::at)
                    .find(|&c| {
                        d.candidates
                            .option(c)
                            .is_some_and(|o| matches!(o, Opt::Pass | Opt::Done))
                    })
                    .unwrap_or(Choice::at(0));
                apply(s, &t, x, &mut Replay, pass);
            }
        }
        assert_eq!(saw_may, take.is_some(), "may prompt mismatch");
    };

    // 1. Decline on first event -> does NOT consume `do_only_once_each_turn`.
    let l0 = s.player(Seat::P0).life();
    cast_and_may(&mut s, &mut x, lose_1, Some(false));
    assert_eq!(s.player(Seat::P0).life(), l0);

    // 2. Second event still offers the May; take it (+3).
    let l1 = s.player(Seat::P0).life();
    cast_and_may(&mut s, &mut x, lose_2, Some(true));
    assert_eq!(s.player(Seat::P0).life(), l1 + 3);

    // 3. Third event no longer offers the May.
    let l2 = s.player(Seat::P0).life();
    cast_and_may(&mut s, &mut x, lose_3, None);
    assert_eq!(s.player(Seat::P0).life(), l2);
}

#[test]
fn combat_damage_to_players_together_simultaneous_and_two_steps() {
    let (t, mut s) = deal_seats::<3>();
    s.board().begin_at(1, Seat::P0, TurnStep::BeginningOfCombat);
    put(&mut s, &t, Seat::P0, WATCH_COMBAT.name, Zone::Battlefield);
    let a1 = put(&mut s, &t, Seat::P0, TWO_TWO.name, Zone::Battlefield);
    let a2 = put(&mut s, &t, Seat::P0, TWO_TWO.name, Zone::Battlefield);
    let mut x = Scratch::recording();
    let start = s.player(Seat::P0).life();

    let mut attacked_a1 = false;
    let mut attacked_a2 = false;
    for _ in 0..120 {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("game ended");
        };
        if d.kind == DecisionKind::Priority
            && d.player == Seat::P0
            && s.turn().step() == TurnStep::PostcombatMain
        {
            break;
        }
        let choice = match d.kind {
            DecisionKind::Attacker if !attacked_a1 => {
                attacked_a1 = true;
                (0..d.len())
                    .map(Choice::at)
                    .find(|&c| d.candidates.option(c) == Some(Opt::attack(a1)))
                    .unwrap()
            }
            DecisionKind::Attacker if !attacked_a2 => {
                attacked_a2 = true;
                (0..d.len())
                    .map(Choice::at)
                    .find(|&c| d.candidates.option(c) == Some(Opt::attack(a2)))
                    .unwrap()
            }
            DecisionKind::AttackTarget => {
                let target_idx =
                    usize::from(!s.object(a1).is_attacking() || s.object(a2).is_attacking());
                Choice::at(target_idx.min(d.len().saturating_sub(1)))
            }
            _ => (0..d.len())
                .map(Choice::at)
                .find(|&c| {
                    d.candidates
                        .option(c)
                        .is_some_and(|o| matches!(o, Opt::Pass | Opt::Done))
                })
                .unwrap_or(Choice::at(0)),
        };
        apply(&mut s, &t, &mut x, &mut Replay, choice);
    }
    assert_eq!(s.player(Seat::P1).life(), start - 2);
    assert_eq!(s.player(Seat::P2).life(), start - 2);
    assert_eq!(
        s.player(Seat::P0).life(),
        start + 1,
        "two attackers hitting two players simultaneously trigger ONCE"
    );
}

#[test]
fn combat_damage_to_players_together_first_strike_is_two_steps() {
    let (t, mut s) = deal_seats::<3>();
    s.board().begin_at(1, Seat::P0, TurnStep::BeginningOfCombat);
    put(&mut s, &t, Seat::P0, WATCH_COMBAT.name, Zone::Battlefield);
    let a1 = put(&mut s, &t, Seat::P0, FIRST_STRIKER.name, Zone::Battlefield);
    let a2 = put(&mut s, &t, Seat::P0, TWO_TWO.name, Zone::Battlefield);
    let mut x = Scratch::recording();
    let start = s.player(Seat::P0).life();

    let mut attacked_a1 = false;
    let mut attacked_a2 = false;
    for _ in 0..120 {
        let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
            panic!("game ended");
        };
        if d.kind == DecisionKind::Priority
            && d.player == Seat::P0
            && s.turn().step() == TurnStep::PostcombatMain
        {
            break;
        }
        let choice = match d.kind {
            DecisionKind::Attacker if !attacked_a1 => {
                attacked_a1 = true;
                (0..d.len())
                    .map(Choice::at)
                    .find(|&c| d.candidates.option(c) == Some(Opt::attack(a1)))
                    .unwrap()
            }
            DecisionKind::Attacker if !attacked_a2 => {
                attacked_a2 = true;
                (0..d.len())
                    .map(Choice::at)
                    .find(|&c| d.candidates.option(c) == Some(Opt::attack(a2)))
                    .unwrap()
            }
            DecisionKind::AttackTarget => {
                let target_idx =
                    usize::from(!s.object(a1).is_attacking() || s.object(a2).is_attacking());
                Choice::at(target_idx.min(d.len().saturating_sub(1)))
            }
            _ => (0..d.len())
                .map(Choice::at)
                .find(|&c| {
                    d.candidates
                        .option(c)
                        .is_some_and(|o| matches!(o, Opt::Pass | Opt::Done))
                })
                .unwrap_or(Choice::at(0)),
        };
        apply(&mut s, &t, &mut x, &mut Replay, choice);
    }
    assert_eq!(s.player(Seat::P1).life(), start - 2);
    assert_eq!(s.player(Seat::P2).life(), start - 2);
    assert_eq!(
        s.player(Seat::P0).life(),
        start + 2,
        "first strike and normal combat damage are two distinct steps"
    );
}
