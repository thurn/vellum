//! Teams that share their turns (CR 805.4, 805.5, 805.8): each active player untaps, draws, plays a
//! land and discards, a team is asked for priority from its primary player on, and an extra turn, a
//! skipped step or the control of a turn is the team's.

use vellum_card::effect::build::{control_player, extra_turn, gain_life, target_player, you};
use vellum_card::{
    Ability, CardDef, Cost, Duration, Effect, Face, Filter, Governed, PlayerRules, Players,
    RuleChange, TargetSpec, Types, When, mana,
};
use vellum_kernel::effects::{Continuous, Skip};
use vellum_kernel::format::Format;
use vellum_kernel::store::Duration as Lasts;
use vellum_module_testing::teams::{
    ALTERNATING_TEAMS, ARCHENEMY, THREE_HEADED_GIANT, TWO_HEADED_GIANT,
};

use super::{Slot, Table};
use crate::LAND;
use crate::facade::ids::Seat;
use crate::facade::state::{TurnStep, Zone};
use crate::facade::{CardTable, Decision, DecisionKind, Decklist, Large, Opt};

const P0: Seat = Seat::P0;
const P1: Seat = Seat::P1;
const P2: Seat = Seat::P2;
const P3: Seat = Seat::P3;

static BEAR: CardDef = vellum_card::card(
    "Test Bear",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(2, 2)],
);

/// A free instant.
const fn instant(abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::INSTANT,
        abilities,
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

/// "You gain 1 life."
static TONIC: CardDef = vellum_card::card(
    "Test Tonic",
    &[instant(&[Ability::spell().effect(&gain_life(you(), 1))])],
);

/// Time Walk's "Take an extra turn after this one.", as an instant.
static WALK: CardDef = vellum_card::card(
    "Test Walk",
    &[instant(&[Ability::spell().effect(&extra_turn(you()))])],
);

/// "Each player takes an extra turn after this one."
static WALKS: CardDef = vellum_card::card(
    "Test Walks",
    &[instant(&[
        Ability::spell().effect(&extra_turn(Players::EachPlayer))
    ])],
);

/// Mindslaver's "You control target player during that player's next turn."
static SLAVER: CardDef = vellum_card::card(
    "Test Slaver",
    &[instant(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&control_player(target_player()))])],
);

/// "You may choose not to untap this artifact during your untap step."
static PRISON: CardDef = vellum_card::card(
    "Test Prison",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&vellum_card::phrases::MAY_STAY_TAPPED)])],
);

/// "Players can't untap more than one creature during their untap steps."
static SMOKE: CardDef = vellum_card::card(
    "Test Smoke",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::UntapAtMost {
                permanents: Filter::Types(Types::CREATURE),
                limit: 1,
            },
            when: When::Never,
        })])],
);

/// "Until your next turn, you gain no life."
static FAST: CardDef = vellum_card::card(
    "Test Fast",
    &[instant(&[Ability::spell().effect(&Effect::ChangeRule {
        rule: &RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::CANT_GAIN_LIFE),
            when: When::AsUsual,
        },
        duration: Duration::UntilYourNextTurn,
    })])],
);

/// "{0}: You gain 1 life." Whoever controls it is always asked for priority, because they have
/// something to do with it.
static FONT: CardDef = vellum_card::card(
    "Test Font",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::mana(mana("{0}"))).effect(&gain_life(you(), 1))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &FONT, &BEAR, &TONIC, &WALK, &WALKS, &SLAVER, &PRISON, &SMOKE, &FAST,
]);

const DECK: &Decklist = &[
    (30, "Test Land"),
    (6, "Test Bear"),
    (4, "Test Tonic"),
    (4, "Test Walk"),
    (4, "Test Walks"),
    (4, "Test Slaver"),
    (4, "Test Prison"),
    (2, "Test Smoke"),
    (2, "Test Fast"),
    (4, "Test Font"),
];

/// [`super::deal`], where every player is asked each time they have priority.
fn deal(format: Format, seats: usize, turn: u16, active: Seat) -> Table {
    let mut g = super::deal(format, seats, &CARDS, DECK, (turn, active));
    for &player in &Seat::ALL[..seats] {
        g.put(player, "Test Font", Zone::Battlefield);
    }
    g
}

impl Table {
    /// Has `caster` cast the card in `slot` once they are asked, everyone before them passing, and
    /// answers its target, if it has one, with `target`.
    fn cast(&mut self, caster: Seat, slot: Slot, target: Option<Seat>) {
        let d = self.play_until(|_, d| d.player == caster && d.kind == DecisionKind::Priority);
        self.pick(
            &d,
            |opt| matches!(opt, Opt::Cast { slot: s, .. } if s == slot),
        );
        if let Some(target) = target {
            let d = self.decide();
            assert_eq!(d.player, caster);
            self.pick(&d, |opt| opt == Opt::Player(target));
        }
        assert_eq!(self.s.stack().len(), 1, "a spell on the stack");
    }

    /// The numbers of the turns from this one to `last` with whose they are.
    fn turns_to(&mut self, last: u16) -> Vec<Seat> {
        let mut turns = vec![self.s.turn().active()];
        while self.s.turn().number() < last {
            let next = self.s.turn().number() + 1;
            self.play_until(|s, _| s.turn().number() == next);
            turns.push(self.s.turn().active());
        }
        turns
    }
}

/// CR 805.4b, 805.4c: "Each player on a team draws a card during that team's draw step" and "may play
/// a land during each of that team's turns". Each untaps and discards too, and the next turn is the
/// other team's.
#[test]
fn both_teammates_untap_draw_play_a_land_and_discard_in_one_turn() {
    let mut g = deal(TWO_HEADED_GIANT, 4, 2, P2);
    let bears = [P0, P1, P2, P3].map(|player| g.put(player, "Test Bear", Zone::Battlefield));
    for bear in bears {
        g.tap(bear);
    }
    for player in [P0, P1] {
        g.put(player, "Test Land", Zone::Hand);
    }
    let before = [P0, P1, P2, P3].map(|player| g.hand(player));
    let d = g.play_to(3, TurnStep::PrecombatMain);
    assert_eq!((g.s.turn().active(), d.player), (P0, P0));
    let begun = [P0, P1, P2, P3].map(|player| g.s.turns_begun(player));
    assert_eq!(
        begun,
        [2, 2, 1, 1],
        "the third turn of the game is each teammate's second"
    );
    assert_eq!(
        bears.map(|bear| g.is_tapped(bear)),
        [false, false, true, true]
    );
    assert_eq!([P0, P1].map(|p| g.hand(p)), [before[0] + 1, before[1] + 1]);
    for player in [P0, P1] {
        let d = g.play_until(|_, d| d.player == player);
        let land = |opt| matches!(opt, Opt::PlayLand(_));
        g.pick(&d, land);
        assert_eq!(g.s.player(player).lands_played(), 1);
        let lands = (g.s.battlefield().iter())
            .filter(|&&slot| {
                g.s.controller(slot) == player && g.s.definition_name(&g.t, slot) == "Test Land"
            })
            .count();
        assert_eq!(lands, 1, "{player:?} controls the land they played");
        let d = g.decide();
        assert_eq!(d.player, P0, "the team is asked from its primary player on");
        assert!(!d.candidates.options().any(land));
    }
    for (player, cards) in [(P0, 9), (P1, 10)] {
        while g.hand(player) < cards {
            g.put(player, "Test Land", Zone::Hand);
        }
    }
    let mut discards = Vec::new();
    while g.s.turn().number() == 3 {
        let d = g.decide();
        if g.s.turn().number() == 3 {
            if d.kind != DecisionKind::Priority && g.s.turn().step() == TurnStep::Cleanup {
                discards.push(d.player);
            }
            g.first();
        }
    }
    assert_eq!(discards, [P0, P0, P1, P1, P1]);
    assert_eq!([P0, P1].map(|player| g.hand(player)), [7, 7]);
    assert_eq!(g.s.turn().active(), P2);
}

/// CR 103.8b: "the team who plays first skips the draw step of their first turn."
#[test]
fn the_team_that_plays_first_skips_its_first_draw_for_both_players() {
    let sideboards: [&Decklist; 4] = [&[]; 4];
    let t = crate::facade::GameTable::for_seats(TWO_HEADED_GIANT, &CARDS, &[DECK; 4], &sideboards)
        .unwrap();
    let mut s = crate::facade::State::<Large>::deal(&t, 3, crate::facade::Profile::EXACT).unwrap();
    s.board().begin_before_turn(1, P1);
    let mut g = Table {
        t,
        s,
        x: crate::facade::Scratch::recording(),
    };
    for player in [P0, P1, P2, P3] {
        g.put(player, "Test Font", Zone::Battlefield);
    }
    assert_eq!(
        g.s.turn().starting_player(),
        P0,
        "the team's primary player"
    );
    g.play_to(1, TurnStep::PrecombatMain);
    assert_eq!([P0, P1, P2, P3].map(|player| g.hand(player)), [0; 4]);
    g.play_to(2, TurnStep::PrecombatMain);
    assert_eq!(g.s.turn().active(), P2);
    assert_eq!([P0, P1, P2, P3].map(|player| g.hand(player)), [0, 0, 1, 1]);
}

/// The steps of the first turn in which a player has priority, up to the precombat main phase.
fn first_turn_priority_steps(seats: usize) -> Vec<TurnStep> {
    let sideboards: Vec<&Decklist> = vec![&[]; seats];
    let decks = vec![DECK; seats];
    let t = crate::facade::GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &decks, &sideboards)
        .unwrap();
    let mut s = crate::facade::State::<Large>::deal(&t, 3, crate::facade::Profile::EXACT).unwrap();
    s.board().begin_before_turn(1, P0);
    let mut g = Table {
        t,
        s,
        x: crate::facade::Scratch::recording(),
    };
    for &player in &Seat::ALL[..seats] {
        g.put(player, "Test Font", Zone::Battlefield);
    }
    let mut steps = Vec::new();
    while steps.last() != Some(&TurnStep::PrecombatMain) {
        let d = g.decide();
        if g.s.turn().number() == 1 && d.kind == DecisionKind::Priority {
            steps.push(g.s.turn().step());
        }
        g.first();
    }
    steps.dedup();
    steps
}

/// CR 103.8a: "In a two-player game, the player who plays first skips the draw step" of their
/// first turn, so nobody has priority in one. With more players nobody skips it (CR 103.8c).
#[test]
fn only_a_two_player_game_has_no_draw_step_in_its_first_turn() {
    use TurnStep::{Draw, PrecombatMain, Upkeep};
    assert_eq!(first_turn_priority_steps(2), [Upkeep, PrecombatMain]);
    assert_eq!(first_turn_priority_steps(3), [Upkeep, Draw, PrecombatMain]);
}

/// CR 805.5: "Teams have priority, not individual players." After either teammate acts, each team is
/// asked from its primary player on, and once all have passed the active team has priority.
#[test]
fn a_team_has_priority_from_its_primary_player_on() {
    let mut g = deal(TWO_HEADED_GIANT, 4, 1, P0);
    for (caster, order) in [(P1, [P0, P1, P2, P3]), (P3, [P2, P3, P0, P1])] {
        let tonic = g.put(caster, "Test Tonic", Zone::Hand);
        g.cast(caster, tonic, None);
        assert_eq!(g.passes(), order);
        assert!(g.s.stack().is_empty());
        assert_eq!(g.s.turn().priority(), P0);
        assert_eq!(g.s.turn().step(), TurnStep::PrecombatMain);
    }
    assert_eq!(g.passes(), [P0, P1, P2, P3]);
    assert_ne!(g.s.turn().step(), TurnStep::PrecombatMain);
}

/// CR 805.8: "that player's team takes the extra turn", and one turn if one effect gives several
/// teammates theirs.
#[test]
fn an_extra_turn_for_either_teammate_is_one_turn_of_the_team() {
    for caster in [P0, P1] {
        let mut g = deal(TWO_HEADED_GIANT, 4, 1, P0);
        let walk = g.put(caster, "Test Walk", Zone::Hand);
        g.cast(caster, walk, None);
        assert_eq!(g.turns_to(4), [P0, P0, P2, P0], "cast by {caster:?}");
    }
    let mut g = deal(TWO_HEADED_GIANT, 4, 1, P0);
    let walks = g.put(P1, "Test Walks", Zone::Hand);
    g.cast(P1, walks, None);
    // The turn created last is taken first (CR 500.7).
    assert_eq!(g.turns_to(5), [P0, P2, P0, P2, P0]);
}

/// CR 805.8: "If an effect causes a player to skip a step, phase, or turn, that player's team does
/// so."
#[test]
fn a_skipped_turn_is_the_teams() {
    let mut g = deal(TWO_HEADED_GIANT, 4, 1, P0);
    let skipper = g.s.turn_taker(P3);
    let source = {
        let bear = g.put(P0, "Test Bear", Zone::Battlefield);
        g.s.copiable(bear).record(&g.t).0
    };
    let skip = Continuous::SkipNext(skipper, Skip::Turn);
    g.s.start_effect(source, skip, Lasts::Indefinite).unwrap();
    assert_eq!(vellum_engine::next_turn_player(&g.s, &g.t), P0);
    assert_eq!(g.turns_to(3), [P0, P0, P2]);
}

/// CR 805.8: "the first player controls the affected player's team."
#[test]
fn control_of_one_players_turn_is_control_of_both() {
    for target in [P2, P3] {
        let mut g = deal(TWO_HEADED_GIANT, 4, 1, P0);
        let slaver = g.put(P1, "Test Slaver", Zone::Hand);
        g.cast(P1, slaver, Some(target));
        g.play_to(2, TurnStep::Upkeep);
        let deciders: Vec<(Seat, Seat)> = (0..4)
            .map(|_| {
                let d = g.decide();
                g.pass();
                (d.player, d.decider)
            })
            .collect();
        assert_eq!(deciders, [(P2, P1), (P3, P1), (P0, P0), (P1, P1)]);
        g.play_to(3, TurnStep::Upkeep);
        assert_eq!([P2, P3].map(|player| g.s.decider(player)), [P2, P3]);
    }
}

/// A teammate who controls their own team's turn decides for the others too.
#[test]
fn a_player_can_control_their_teammate() {
    let mut g = deal(TWO_HEADED_GIANT, 4, 2, P2);
    let slaver = g.put(P0, "Test Slaver", Zone::Hand);
    g.cast(P0, slaver, Some(P1));
    g.play_to(3, TurnStep::Upkeep);
    assert_eq!([P0, P1, P2, P3].map(|p| g.s.decider(p)), [P0, P0, P2, P3]);
}

/// Without shared turns each player has their own turn, and priority goes around from whoever acted,
/// in a game with teams or without.
#[test]
fn without_shared_turns_priority_goes_around_the_table() {
    for format in [Format::CONSTRUCTED, ALTERNATING_TEAMS] {
        let mut g = deal(format, 4, 1, P0);
        for (caster, order) in [(P1, [P1, P2, P3, P0]), (P3, [P3, P0, P1, P2])] {
            let tonic = g.put(caster, "Test Tonic", Zone::Hand);
            g.cast(caster, tonic, None);
            assert_eq!(g.passes(), order);
            assert_eq!(g.s.turn().priority(), P0);
        }
        assert_eq!(g.turns_to(5), [P0, P1, P2, P3, P0]);
    }
}

/// With separate totals the primary player of the active team leaves during its turn (CR 805.2, CR
/// 805.8). The next teammate is the active and the primary player, and what waited for the one who
/// left is still the team's.
#[test]
fn the_turn_goes_on_with_the_next_teammate_when_the_primary_player_leaves() {
    let mut g = deal(ARCHENEMY, 4, 2, P1);
    assert_eq!(g.s.turn().starting_player(), P0);
    let walk = g.put(P1, "Test Walk", Zone::Hand);
    g.cast(P1, walk, None);
    assert_eq!(g.passes(), [P1, P2, P3, P0]);
    g.concede(P1);
    assert_eq!((g.s.turn().active(), g.s.primary(P3)), (P2, P2));
    assert_eq!(g.passes(), [P2, P3, P0]);
    // The extra turn, the archenemy's, and then the team's again.
    assert_eq!(g.turns_to(5), [P2, P2, P0, P2]);
}

/// The whole active team leaves (CR 800.4j): the turn goes on without an active player, and the next
/// one is the other team's.
#[test]
fn a_turn_goes_on_when_the_whole_team_has_left() {
    let mut g = deal(ARCHENEMY, 5, 3, P0);
    g.play_to(4, TurnStep::Upkeep);
    for player in [P1, P2, P3] {
        g.concede(player);
        assert_ne!(g.s.turn().priority(), player);
    }
    let d = g.decide();
    assert_eq!((g.s.turn().active(), d.player), (Seat::P4, Seat::P4));
    // Of the archenemy and the last of their enemies, the archenemy goes next.
    assert_eq!(g.turns_to(6), [Seat::P4, P0, Seat::P4]);
}

/// Aeon Engine's "Reverse the game's turn order." The teams follow in the other order, and each is
/// still asked from its primary player on.
#[test]
fn a_reversed_turn_order_goes_team_by_team() {
    let mut g = deal(THREE_HEADED_GIANT, 6, 1, P0);
    g.s.reverse_turn_order();
    let all = [P0, P1, P2, P3, Seat::P4, Seat::P5];
    assert_eq!(g.passes(), all);
    let tonic = g.put(Seat::P5, "Test Tonic", Zone::Hand);
    g.cast(Seat::P5, tonic, None);
    assert_eq!(g.passes(), [P3, Seat::P4, Seat::P5, P0, P1, P2]);
    let order: Vec<Seat> = g.s.players_in_turn_order(g.s.players()).collect();
    assert_eq!(order, all);
    assert_eq!(g.turns_to(4), [P0, P3, P0, P3]);
}

/// Three teams, where reversing the order changes who comes next (CR 103.1).
#[test]
fn a_reversed_order_of_three_teams_runs_the_other_way() {
    use vellum_kernel::format::{TeamRules, Teams};
    const THREE_TEAMS: Format = {
        let mut rules = THREE_HEADED_GIANT.rules();
        if let Teams::Of(teams) = rules.teams {
            rules.teams = Teams::Of(TeamRules {
                of_seat: [0, 0, 1, 1, 2, 2],
                ..teams
            });
        }
        Format::new(rules)
    };
    let mut g = deal(THREE_TEAMS, 6, 1, P0);
    let (p4, p5) = (Seat::P4, Seat::P5);
    let order = |g: &Table, first| -> Vec<Seat> {
        (g.s.players_in_turn_order_from(first, g.s.players())).collect()
    };
    assert_eq!(order(&g, P3), [P2, P3, p4, p5, P0, P1]);
    g.s.reverse_turn_order();
    assert_eq!(order(&g, P0), [P0, P1, p4, p5, P2, P3]);
    assert_eq!(order(&g, P3), [P2, P3, P0, P1, p4, p5]);
    let walk: Vec<Seat> = [P0, P1, P2, P3, p4, p5].map(|p| g.s.next_player(p)).into();
    assert_eq!(walk, [P1, p4, P3, P0, p5, P2]);
    assert_eq!(g.turns_to(4), [P0, p4, P2, P0]);
}

/// Who is asked what stays tapped or untaps, and `true` for the permanents tapped afterwards. Each
/// player asked picks their first permanent.
fn untap_with_choices(g: &mut Table) -> Vec<Seat> {
    let question =
        |s: &crate::facade::State<Large>, _: &Decision<Large>| s.turn().step() == TurnStep::Untap;
    let mut asked = Vec::new();
    let mut d = g.play_until(|s, d| question(s, d) || s.turn().number() == 3);
    while question(&g.s, &d) {
        asked.push(d.player);
        g.pick(&d, |opt| matches!(opt, Opt::Object(_)));
        d = g.decide();
    }
    asked
}

/// CR 502.3 with two active players: each chooses which of their own permanents stay tapped, or
/// which a limit lets untap, before anything untaps.
#[test]
fn each_active_player_answers_the_untap_steps_questions() {
    let mut g = deal(TWO_HEADED_GIANT, 4, 2, P2);
    let prisons = [P0, P1].map(|player| g.put(player, "Test Prison", Zone::Battlefield));
    for prison in prisons {
        g.tap(prison);
    }
    // The enemies have a permanent that says so too, which nobody asks about in this step.
    let theirs = g.put(P2, "Test Prison", Zone::Battlefield);
    g.tap(theirs);
    let bear = g.put(P1, "Test Bear", Zone::Battlefield);
    g.tap(bear);
    assert_eq!(untap_with_choices(&mut g), [P0, P1]);
    assert_eq!(prisons.map(|prison| g.is_tapped(prison)), [true, true]);
    assert!(!g.is_tapped(bear) && g.is_tapped(theirs));

    let mut g = deal(TWO_HEADED_GIANT, 4, 2, P2);
    g.put(P2, "Test Smoke", Zone::Battlefield);
    let mut bears = Vec::new();
    for player in [P0, P0, P1, P1] {
        let bear = g.put(player, "Test Bear", Zone::Battlefield);
        // Different counters, so that the two are not alike and a choice is asked.
        if bears.len() % 2 == 1 {
            (g.s.board())
                .set_counters(bear, vellum_card::CounterKind::Charge, 1)
                .unwrap();
        }
        g.tap(bear);
        bears.push(bear);
    }
    assert_eq!(untap_with_choices(&mut g), [P0, P1]);
    let untapped = bears.iter().map(|&bear| !g.is_tapped(bear));
    let untapped: Vec<bool> = untapped.collect();
    // One of each player's, not one of the team's.
    assert_eq!(
        [&untapped[..2], &untapped[2..]].map(|two| two[0] != two[1]),
        [true; 2]
    );
}

/// A player who leaves while the untap step asks them leaves the rest of its questions to the
/// teammate after them, and what they answered before stays.
#[test]
fn the_untap_steps_questions_go_on_with_the_next_teammate() {
    let mut g = deal(ARCHENEMY, 4, 3, P0);
    let prisons = [P1, P2, P3].map(|player| g.put(player, "Test Prison", Zone::Battlefield));
    for prison in prisons {
        g.tap(prison);
    }
    let mut d = g.play_until(|s, _| s.turn().step() == TurnStep::Untap);
    assert_eq!(d.player, P1);
    g.concede(P1);
    d = g.decide();
    assert_eq!((g.s.turn().active(), d.player), (P2, P2));
    g.pick(&d, |opt| matches!(opt, Opt::Object(_)));
    d = g.decide();
    assert_eq!(d.player, P3);
    g.concede(P3);
    g.play_to(4, TurnStep::Upkeep);
    assert!(g.is_tapped(prisons[1]), "P2 kept theirs tapped");
}

/// "Until your next turn" ends as the team's next turn begins, for the teammate too (CR 805.4), and
/// not as the other team's does.
#[test]
fn an_effect_until_a_teammates_next_turn_ends_as_the_teams_begins() {
    let mut g = deal(TWO_HEADED_GIANT, 4, 1, P0);
    let fast = g.put(P1, "Test Fast", Zone::Hand);
    g.cast(P1, fast, None);
    g.passes();
    let fasts = |g: &Table| g.s.rules_made_for(P1).count();
    assert_eq!(fasts(&g), 1);
    g.play_to(2, TurnStep::PrecombatMain);
    assert_eq!(fasts(&g), 1);
    g.play_to(3, TurnStep::Upkeep);
    assert_eq!(fasts(&g), 0);
}

/// A player who leaves while they discard in the cleanup step leaves the step to the teammates who
/// still have cards to discard (CR 514.1).
#[test]
fn the_cleanup_steps_discards_go_on_with_the_next_teammate() {
    let mut g = deal(ARCHENEMY, 4, 2, P1);
    for (player, cards) in [(P1, 9), (P2, 8), (P3, 7)] {
        // A hand of cards that are all alike asks nothing.
        g.put(player, "Test Bear", Zone::Hand);
        while g.hand(player) < cards {
            g.put(player, "Test Land", Zone::Hand);
        }
    }
    let discards = |s: &crate::facade::State<Large>, d: &Decision<Large>| {
        s.turn().step() == TurnStep::Cleanup && d.kind == DecisionKind::ChooseObject
    };
    assert_eq!(g.play_until(discards).player, P1);
    assert_eq!(g.s.turn().number(), 2);
    g.first();
    g.concede(P1);
    assert_eq!(g.play_until(discards).player, P2);
    g.first();
    let d = g.decide();
    assert_eq!(
        (g.s.turn().number(), g.s.turn().active(), d.player),
        (3, P0, P0)
    );
    assert_eq!([P2, P3].map(|player| g.hand(player)), [7, 7]);
}
