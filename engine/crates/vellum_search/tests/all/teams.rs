//! Games with teams. Teammates have one value, their team's. In hand-built positions the rollout
//! policy and the long search help a teammate, spare them and hurt only their enemies.

use vellum_cards::{CARDS, names};
use vellum_engine::state::CounterKind;
use vellum_engine::{
    Choice, Decision, DecisionKind, Decklist, Format, GameTable, Large, LargeSlot, Opt, Outcome,
    Profile, Replay, Scratch, Seat, SlotId, State, Step, TurnStep, Zone, ZoneKey, apply, next,
    observe, rederive,
};
use vellum_module_testing::teams::{ALTERNATING_TEAMS, ARCHENEMY, EMPEROR, TWO_HEADED_GIANT};
use vellum_search::{
    APP_OPPONENT, Agent, AgentDecision, CardValues, GreedyAgent, LongSearch, Settings, Values,
    evaluate, outcome_values,
};

const DECK: &Decklist = &[(20, names::SWAMP), (20, names::HILL_GIANT)];

fn deal(format: Format, seats: usize) -> (GameTable, State<Large>, CardValues) {
    let decks = vec![DECK; seats];
    let sideboards: Vec<&Decklist> = vec![&[]; seats];
    let t = GameTable::for_seats(format, &CARDS, &decks, &sideboards).unwrap();
    let s = State::<Large>::deal(&t, 5, Profile::EXACT).unwrap();
    let values = CardValues::new(&t);
    (t, s, values)
}

/// Puts a creature of `owner`'s from their library onto the battlefield.
fn creature(t: &GameTable, s: &mut State<Large>, owner: Seat) {
    let slot = (s.library(owner).iter().copied())
        .chain({
            let hand = s.zone(ZoneKey::Of(owner, Zone::Hand));
            <LargeSlot as SlotId>::all().filter(move |&slot| hand.contains(slot))
        })
        .find(|&slot| s.definition_name(t, slot) == names::HILL_GIANT)
        .expect("a Hill Giant");
    s.board().place(slot, Zone::Battlefield).unwrap();
    rederive(s, t).unwrap();
}

/// The sum of one value for each team, taking its first seat.
fn one_per_team(s: &State<Large>, values: &Values) -> f64 {
    s.seated()
        .in_seat_order()
        .filter(|&p| s.team(p).in_seat_order().next() == Some(p))
        .map(|p| values[p.index()])
        .sum()
}

#[test]
fn teammates_have_one_value_and_the_teams_values_sum_to_one() {
    for (format, seats) in [(ARCHENEMY, 4), (EMPEROR, 6)] {
        let (t, mut s, values) = deal(format, seats);
        creature(&t, &mut s, Seat::P2);
        let scores = evaluate(&s, t.format(), &values);
        for p in s.seated().in_seat_order() {
            for q in s.team(p).in_seat_order() {
                assert_eq!(scores[p.index()], scores[q.index()]);
            }
        }
        assert!((one_per_team(&s, &scores) - 1.0).abs() < 1e-12);
    }
}

#[test]
fn a_win_is_each_members_and_a_draw_is_shared_by_team() {
    let (_, mut s, _) = deal(ARCHENEMY, 4);
    let win = outcome_values(Outcome::Win(Seat::P1), &s);
    assert_eq!(win[..4], [0.0, 1.0, 1.0, 1.0]);
    let draw = outcome_values(Outcome::Draw, &s);
    assert_eq!(draw[..4], [0.5; 4]);
    // A teammate who has left wins, or draws, with their team.
    s.mark_left(Seat::P2);
    assert_eq!(outcome_values(Outcome::Win(Seat::P1), &s), win);
    assert_eq!(outcome_values(Outcome::Draw, &s), draw);
}

#[test]
fn the_archenemy_gains_as_any_enemy_leaves() {
    let (t, s, values) = deal(ARCHENEMY, 4);
    let before = evaluate(&s, t.format(), &values)[0];
    for enemy in [Seat::P1, Seat::P2, Seat::P3] {
        let mut without = s.clone();
        without.mark_left(enemy);
        assert!(evaluate(&without, t.format(), &values)[0] > before);
    }
}

#[test]
fn an_emperors_life_is_worth_more_than_a_stronger_generals() {
    let (t, mut s, values) = deal(EMPEROR, 6);
    // P0 is a general well ahead of P1, their emperor.
    creature(&t, &mut s, Seat::P0);
    creature(&t, &mut s, Seat::P0);
    let team = |s: &State<Large>| evaluate(s, t.format(), &values)[Seat::P1.index()];
    let before = team(&s);
    let [general, emperor] = [Seat::P0, Seat::P1].map(|p| {
        let mut hurt = s.clone();
        hurt.board().set_life(p, 15_i32.into());
        before - team(&hurt)
    });
    assert!(emperor > general, "{emperor} against {general}");
}

/// The cards of the positions below.
const CARDS_IN_PLAY: &Decklist = &[
    (6, names::PLAINS),
    (6, names::ISLAND),
    (6, names::SWAMP),
    (6, names::MOUNTAIN),
    (6, names::FOREST),
    (4, names::HILL_GIANT),
    (4, names::CRAW_WURM),
    (2, names::ANCESTRAL_RECALL),
    (2, names::BATTLEGROWTH),
    (2, names::CONTENTIOUS_PLAN),
    (2, names::COUNTERSPELL),
    (2, names::DIABOLIC_EDICT),
    (2, names::DOOM_BLADE),
    (2, names::GIANT_GROWTH),
    (2, names::MIZZIUM_MORTARS),
    (2, names::PACIFISM),
    (2, names::PREY_UPON),
];

/// A position in which an agent plays P0. With [`ALTERNATING_TEAMS`], P0 and P2 are a team
/// against P1 and P3, and each player has their own turn.
struct Position {
    t: GameTable,
    s: State<Large>,
    x: Scratch<Large>,
}

impl Position {
    /// The first main phase of `active`, with nothing on the battlefield or in any hand.
    fn new(format: Format, active: Seat) -> Position {
        let seats = usize::from(format.rules().seats.min);
        let decks = vec![CARDS_IN_PLAY; seats];
        let sideboards: Vec<&Decklist> = vec![&[]; seats];
        let t = GameTable::for_seats(format, &CARDS, &decks, &sideboards).unwrap();
        let mut s = State::<Large>::deal(&t, 5, Profile::EXACT).unwrap();
        for p in s.seated().in_seat_order() {
            let hand = s.zone(ZoneKey::Of(p, Zone::Hand));
            for slot in <LargeSlot as SlotId>::all().filter(|&slot| hand.contains(slot)) {
                s.board().place(slot, Zone::Library).unwrap();
            }
        }
        s.board().begin_at(5, active, TurnStep::PrecombatMain);
        Position {
            t,
            s,
            x: Scratch::new(),
        }
    }

    /// Puts a card of `owner`'s library named `name` into `zone`.
    fn put(&mut self, owner: Seat, name: &str, zone: Zone) -> LargeSlot {
        let slot = (self.s.library(owner).iter().copied())
            .find(|&slot| self.s.definition_name(&self.t, slot) == name)
            .expect("a card of that name");
        self.s.board().place(slot, zone).unwrap();
        rederive(&mut self.s, &self.t).unwrap();
        slot
    }

    /// Puts a card named `name` onto the battlefield under `owner`'s control.
    fn field(&mut self, owner: Seat, name: &str) -> LargeSlot {
        self.put(owner, name, Zone::Battlefield)
    }

    /// Gives `owner` the card named `name` in hand, and `lands` lands named `land`.
    fn hold(&mut self, owner: Seat, name: &str, lands: usize, land: &str) -> LargeSlot {
        for _ in 0..lands {
            self.field(owner, land);
        }
        self.put(owner, name, Zone::Hand)
    }

    /// Leaves `player` with 5 life, so that a Craw Wurm's attack kills them.
    fn weaken(&mut self, player: Seat) {
        self.s.board().set_life(player, 5.into());
    }

    fn zone(&self, slot: LargeSlot) -> Zone {
        self.s.object(slot).zone()
    }

    fn in_play(&self, slot: LargeSlot) -> bool {
        self.zone(slot) == Zone::Battlefield
    }

    /// Plays to the end of the turn. `script` answers what it wants to of anyone's decisions.
    /// The rest of P0's are `agent`'s, and anyone else passes and does nothing.
    fn play(&mut self, agent: &mut dyn Agent<Large>, script: impl Fn(&Decision<Large>) -> Want) {
        let turn = self.s.turn().number();
        for asked in 0.. {
            let d = match next(&mut self.s, &self.t, &mut self.x, &mut Replay) {
                Step::Decide(d) => d,
                Step::Over(o) => panic!("the game ended: {o:?}"),
            };
            if self.s.turn().number() != turn {
                return;
            }
            let offered = |want: &Opt<Large>| {
                (0..d.len()).map(Choice::at).find(|&c| match *want {
                    // However it is cast or paid for.
                    Opt::Object(slot) => {
                        d.candidates.object(c) == Some(slot)
                            || matches!(d.candidates.option(c),
                                Some(Opt::Cast { slot: cast, .. }) if cast == slot)
                    }
                    want => d.candidates.option(c) == Some(want),
                })
            };
            let nothing = || [Opt::Pass, Opt::Done].iter().find_map(offered);
            let c = match script(&d) {
                Want::Pick(want) if let Some(c) = offered(&want) => c,
                Want::Pick(_) | Want::Agent if d.decider == Seat::P0 => {
                    let obs = observe(&self.s, &self.t, &mut self.x, d.decider);
                    agent.choose(obs, &d, AgentDecision(asked))
                }
                _ => nothing().unwrap_or(Choice(0)),
            };
            apply(&mut self.s, &self.t, &mut self.x, &mut Replay, c);
        }
    }
}

/// What a position's script says about a decision.
enum Want {
    /// This option, where it is offered: an [`Opt::Object`] is a candidate, or the cast of the
    /// card in that slot.
    Pick(Opt<Large>),
    /// A pass, or the end of a choice.
    Nothing,
    /// Whatever the agent says, or nothing for another player.
    Agent,
}

/// Runs `test` with the rollout policy and with the long search at a fixed budget, at which it
/// answers alike from any seed.
fn with_each_agent(
    build: impl Fn() -> Position,
    test: impl Fn(&str, Position, &mut dyn Agent<Large>),
) {
    with_each_agent_at(300_000, build, test);
}

/// [`with_each_agent`] with `work` steps for each of the long search's decisions.
fn with_each_agent_at(
    work: u64,
    build: impl Fn() -> Position,
    test: impl Fn(&str, Position, &mut dyn Agent<Large>),
) {
    let p = build();
    let mut greedy = GreedyAgent::new(&p.t);
    let settings = Settings {
        family: APP_OPPONENT,
        work,
        threads: 1,
        miniature: None,
    };
    let mut long = LongSearch::<Large>::new(&p.t, settings, 3);
    test("the rollout policy", p, &mut greedy);
    test("the long search", build(), &mut long);
}

/// P0 casts Doom Blade ("Destroy target nonblack creature."), and an enemy's Hill Giant is a
/// worse creature than a teammate's Craw Wurm.
#[test]
fn removal_is_aimed_at_an_enemy() {
    with_each_agent(
        || Position::new(ALTERNATING_TEAMS, Seat::P0),
        |name, mut p, agent| {
            let blade = p.hold(Seat::P0, names::DOOM_BLADE, 2, names::SWAMP);
            let [wurm, giant] = [
                p.field(Seat::P2, names::CRAW_WURM),
                p.field(Seat::P1, names::HILL_GIANT),
            ];
            p.play(agent, |d| cast_first(d, blade));
            assert!(p.in_play(wurm) && !p.in_play(giant), "{name}");
        },
    );
}

/// The script in which P0 casts the card in `slot` as soon as they may, and the agent does
/// the rest.
fn cast_first(d: &Decision<Large>, slot: LargeSlot) -> Want {
    if d.decider == Seat::P0 && d.kind == DecisionKind::Priority {
        Want::Pick(Opt::Object(slot))
    } else {
        Want::Agent
    }
}

/// With only a teammate's creature to destroy, P0 keeps Doom Blade.
#[test]
fn removal_is_kept_when_only_a_teammate_has_a_creature() {
    with_each_agent(
        || Position::new(TWO_HEADED_GIANT, Seat::P0),
        |name, mut p, agent| {
            let blade = p.hold(Seat::P0, names::DOOM_BLADE, 2, names::SWAMP);
            let wurm = p.field(Seat::P1, names::CRAW_WURM);
            p.play(agent, |_| Want::Agent);
            assert!(p.in_play(wurm), "{name}");
            assert_eq!(p.zone(blade), Zone::Hand, "{name}");
        },
    );
}

/// P2 attacks P1 with a Hill Giant, and P1 blocks it with a Craw Wurm that could kill P0 on P1's
/// turn. P0's Giant Growth ("Target creature gets +3/+3 until end of turn.") has the teammate's
/// creature kill it.
#[test]
fn a_teammates_blocked_attacker_is_pumped() {
    with_each_agent(
        || Position::new(ALTERNATING_TEAMS, Seat::P2),
        |name, mut p, agent| {
            p.weaken(Seat::P0);
            p.hold(Seat::P0, names::GIANT_GROWTH, 1, names::FOREST);
            let [attacker, blocker] = [
                p.field(Seat::P2, names::HILL_GIANT),
                p.field(Seat::P1, names::CRAW_WURM),
            ];
            let declared = std::cell::Cell::new(false);
            p.play(agent, |d| match d.kind {
                DecisionKind::Attacker => Want::Pick(Opt::attack(attacker)),
                DecisionKind::AttackTarget => Want::Pick(Opt::AttackPlayer(Seat::P1)),
                DecisionKind::Blocker => {
                    declared.set(true);
                    Want::Pick(Opt::Block(blocker))
                }
                _ if declared.get() => Want::Agent,
                _ => Want::Nothing,
            });
            assert!(!p.in_play(blocker), "{name}");
        },
    );
}

/// P2, a teammate, casts a Craw Wurm, and P0 doesn't counter it.
#[test]
fn a_teammates_spell_is_not_countered() {
    with_each_agent(
        || Position::new(ALTERNATING_TEAMS, Seat::P2),
        |name, mut p, agent| {
            let counterspell = p.hold(Seat::P0, names::COUNTERSPELL, 2, names::ISLAND);
            let wurm = p.hold(Seat::P2, names::CRAW_WURM, 6, names::FOREST);
            p.play(agent, |d| match d.decider {
                Seat::P2 => Want::Pick(Opt::Object(wurm)),
                _ => Want::Agent,
            });
            assert!(p.in_play(wurm), "{name}");
            assert_eq!(p.zone(counterspell), Zone::Hand, "{name}");
        },
    );
}

/// Overloaded, Mizzium Mortars "deals 4 damage to each creature you don't control", a
/// teammate's too. P0 doesn't overload it while the team is ahead on board.
#[test]
fn a_sweeper_is_withheld_when_the_team_is_ahead() {
    with_each_agent(
        || Position::new(ALTERNATING_TEAMS, Seat::P0),
        |name, mut p, agent| {
            p.hold(Seat::P0, names::MIZZIUM_MORTARS, 6, names::MOUNTAIN);
            let wurms = [(); 3].map(|()| p.field(Seat::P2, names::CRAW_WURM));
            p.field(Seat::P1, names::HILL_GIANT);
            p.play(agent, |_| Want::Agent);
            assert!(wurms.into_iter().all(|wurm| p.in_play(wurm)), "{name}");
        },
    );
}

/// P3 has the most dangerous board of the two enemies, and P2, a teammate, a still more
/// dangerous one. P0's Hill Giant attacks P3, whose creatures are tapped.
#[test]
fn the_enemy_with_the_most_dangerous_board_is_attacked() {
    with_each_agent(
        || Position::new(ALTERNATING_TEAMS, Seat::P0),
        |name, mut p, agent| {
            p.field(Seat::P0, names::HILL_GIANT);
            for (player, wurms) in [(Seat::P2, 3), (Seat::P3, 2)] {
                for _ in 0..wurms {
                    let wurm = p.field(player, names::CRAW_WURM);
                    p.s.board().set_tapped(wurm, true);
                }
            }
            p.play(agent, |_| Want::Agent);
            let life = |player: Seat| p.s.player(player).life();
            assert!(life(Seat::P3) < life(Seat::P1), "{name}");
        },
    );
}

/// Diabolic Edict ("Target player sacrifices a creature of their choice.") is aimed at the enemy
/// whose Craw Wurm could kill P0 next turn, not at a teammate with one.
#[test]
fn an_edict_is_aimed_at_an_enemy() {
    // The search tries each of the four players, and needs more steps to tell them apart.
    with_each_agent_at(
        1_000_000,
        || Position::new(ALTERNATING_TEAMS, Seat::P0),
        |name, mut p, agent| {
            p.weaken(Seat::P0);
            let edict = p.hold(Seat::P0, names::DIABOLIC_EDICT, 2, names::SWAMP);
            let [friend, enemy] =
                [Seat::P2, Seat::P1].map(|player| p.field(player, names::CRAW_WURM));
            p.play(agent, |d| cast_first(d, edict));
            assert!(p.in_play(friend) && !p.in_play(enemy), "{name}");
        },
    );
}

/// Battlegrowth ("Put a +1/+1 counter on target creature.") goes on a teammate's Hill Giant, not
/// on an enemy's Craw Wurm.
#[test]
fn a_counter_goes_on_a_teammates_creature() {
    with_each_agent(
        || Position::new(ALTERNATING_TEAMS, Seat::P0),
        |name, mut p, agent| {
            let growth = p.hold(Seat::P0, names::BATTLEGROWTH, 1, names::FOREST);
            let giant = p.field(Seat::P2, names::HILL_GIANT);
            p.field(Seat::P1, names::CRAW_WURM);
            p.play(agent, |d| cast_first(d, growth));
            assert_eq!(p.s.counters_of(giant, CounterKind::PlusOne), 1, "{name}");
        },
    );
}

/// P0 proliferates with Contentious Plan: the +1/+1 counter on a teammate's creature and the
/// -1/-1 counter on an enemy's, and not the +1/+1 counter on another enemy's.
#[test]
fn proliferating_helps_a_teammate_and_hurts_an_enemy() {
    with_each_agent(
        || Position::new(ALTERNATING_TEAMS, Seat::P0),
        |name, mut p, agent| {
            let plan = p.hold(Seat::P0, names::CONTENTIOUS_PLAN, 2, names::ISLAND);
            let counters = [
                (Seat::P3, CounterKind::PlusOne),
                (Seat::P2, CounterKind::PlusOne),
                (Seat::P1, CounterKind::MinusOne),
            ]
            .map(|(player, kind)| {
                let giant = p.field(player, names::HILL_GIANT);
                p.s.board().set_counters(giant, kind, 1u8.into()).unwrap();
                (giant, kind)
            });
            rederive(&mut p.s, &p.t).unwrap();
            p.play(agent, |d| cast_first(d, plan));
            let counters = counters.map(|(giant, kind)| p.s.counters_of(giant, kind));
            assert_eq!(counters, [1, 2, 2], "{name}");
        },
    );
}

/// Pacifism ("Enchanted creature can't attack or block.") goes on the enemy's Craw Wurm that could
/// kill P0 next turn, not on a teammate's.
#[test]
fn a_harmful_aura_goes_on_an_enemys_creature() {
    with_each_agent(
        || Position::new(ALTERNATING_TEAMS, Seat::P0),
        |name, mut p, agent| {
            p.weaken(Seat::P0);
            let pacifism = p.hold(Seat::P0, names::PACIFISM, 2, names::PLAINS);
            p.field(Seat::P2, names::CRAW_WURM);
            let enemy = p.field(Seat::P1, names::CRAW_WURM);
            p.play(agent, |d| cast_first(d, pacifism));
            assert_eq!(p.s.object(pacifism).attached_to(), Some(enemy), "{name}");
        },
    );
}

/// P1, an enemy, casts a Craw Wurm, and P2, a teammate, casts Ancestral Recall in response. P0
/// counters the Craw Wurm.
#[test]
fn a_counterspell_is_aimed_at_the_enemys_spell() {
    with_each_agent(
        || Position::new(ALTERNATING_TEAMS, Seat::P1),
        |name, mut p, agent| {
            let counterspell = p.hold(Seat::P0, names::COUNTERSPELL, 2, names::ISLAND);
            let wurm = p.hold(Seat::P1, names::CRAW_WURM, 6, names::FOREST);
            let recall = p.hold(Seat::P2, names::ANCESTRAL_RECALL, 1, names::ISLAND);
            let recalled = std::cell::Cell::new(false);
            p.play(agent, |d| match (d.decider, d.kind) {
                (Seat::P1, _) => Want::Pick(Opt::Object(wurm)),
                (Seat::P2, DecisionKind::Target) => {
                    recalled.set(true);
                    Want::Pick(Opt::Player(Seat::P2))
                }
                (Seat::P2, _) => Want::Pick(Opt::Object(recall)),
                (Seat::P0, DecisionKind::Priority) if recalled.get() => {
                    Want::Pick(Opt::Object(counterspell))
                }
                _ => Want::Agent,
            });
            assert_eq!(p.zone(wurm), Zone::Graveyard, "{name}");
        },
    );
}

/// Prey Upon ("Target creature you control fights target creature you don't control.") has P0's
/// Craw Wurm fight an enemy's Hill Giant, not a teammate's.
#[test]
fn a_teammates_creature_is_not_fought() {
    with_each_agent(
        || Position::new(ALTERNATING_TEAMS, Seat::P0),
        |name, mut p, agent| {
            let prey = p.hold(Seat::P0, names::PREY_UPON, 1, names::FOREST);
            p.field(Seat::P0, names::CRAW_WURM);
            let [friend, enemy] =
                [Seat::P2, Seat::P3].map(|player| p.field(player, names::HILL_GIANT));
            p.play(agent, |d| cast_first(d, prey));
            assert!(p.in_play(friend) && !p.in_play(enemy), "{name}");
        },
    );
}
