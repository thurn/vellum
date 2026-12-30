//! Edge cases for `PickLimit::Distinct(Quality)`, `Effect::FirstWilling`, and `Players::Who`.
//!
//! Covers zero picks, two zero-cost cards, `{X}` in a graveyard treated as mana value 0,
//! simultaneous return before putting a spell on the bottom, empty library, a second opponent
//! accepting in a three-player game, all declining, a simultaneous draw, a protected player,
//! and both modes of the life-loss spell. And `ChoiceEffect::CollectOptions`: a reward that two
//! players choose, a choice that the controller makes for everyone, an offer to each opponent, and a
//! player who leaves while others choose.

use vellum_card::effect::build::{
    cards_in, for_each_player, gain_life, lose_game, lose_life, put_into_graveyard,
    put_into_library, return_to_hand, reveal, sequence, this, those, top_of_library, you,
};
use vellum_card::{
    Ability, Amount, CardDef, Comparison, Condition, Cost, Effect, Face, Filter, Governed,
    LibraryPosition, ManaCost, Modal, Mode, NumberRank, PickLimit, PlayerRules, Players, Prompt,
    Purpose, Quality, Recipients, RuleChange, Types, When, Zone as CardZone,
};
use vellum_kernel::format::Format;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::Seat;
use crate::facade::replacement::event::Sink;
use crate::facade::state::{State, Zone, ZoneKey};
use crate::facade::zone::Place;
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Large, Opt, Outcome, Profile,
    Replay, Scratch, Step, TurnStep, apply, concede, next,
};

type Slot = <Large as crate::facade::Layout>::Slot;

static ZERO_ARTIFACT: CardDef = vellum_card::definition::card(
    "Test Zero Artifact",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .cost(ManaCost::generic(0))],
);

static X_SPELL: CardDef = vellum_card::definition::card(
    "Test X Spell",
    &[Face::EMPTY.types(Types::SORCERY).cost(ManaCost::X)],
);

static ONE_DROP: CardDef = vellum_card::definition::card(
    "Test One Drop",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .cost(ManaCost::generic(1))],
);

static SIX_DROP: CardDef = vellum_card::definition::card(
    "Test Six Drop",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(6, 6)
        .cost(ManaCost::generic(6))],
);

static SEASONS: CardDef = vellum_card::definition::card(
    "Test Seasons Past",
    &[Face::EMPTY
        .types(Types::SORCERY)
        .cost(ManaCost::NONE)
        .abilities(&[Ability::spell().effect(&sequence(&[
            Effect::ChooseCards {
                player: you(),
                among: cards_in(CardZone::Graveyard, &you(), Filter::Any),
                count: Amount::Fixed(u8::MAX),
                limit: PickLimit::Distinct(Quality::ManaValue),
                prompt: Prompt::new(Purpose::Choose),
            },
            return_to_hand(those()),
            put_into_library(this(), LibraryPosition::Bottom),
        ]))])],
);

static PRODDER: CardDef = vellum_card::definition::card(
    "Test Sin Prodder",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(3, 2)
        .abilities(&[Ability::activated(Cost::NONE).effect(&sequence(&[
            reveal(top_of_library(&you(), 1)),
            Effect::FirstWilling(
                Players::EachOpponent,
                &sequence(&[
                    put_into_graveyard(those()),
                    Effect::DealDamage {
                        to: Recipients::Players(Players::ThatPlayer),
                        amount: Amount::ManaValue(those()),
                    },
                ]),
                &return_to_hand(those()),
            ),
        ]))])],
);

const AT_13_LIFE: Players = Players::Who(
    &Players::EachPlayer,
    &Condition::Compare(
        Amount::Life(Players::You),
        Comparison::Equal,
        Amount::Fixed(13),
    ),
);

static TRISK: CardDef = vellum_card::definition::card(
    "Test Triskaidekaphobia",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated_modal(
            Cost::NONE,
            &Modal::choose_one(&[
                Mode::new(
                    &sequence(&[lose_game(AT_13_LIFE), gain_life(Players::EachPlayer, 1)]),
                    &[],
                ),
                Mode::new(
                    &sequence(&[lose_game(AT_13_LIFE), lose_life(Players::EachPlayer, 1)]),
                    &[],
                ),
            ]),
        )])],
);

static ANGEL: CardDef = vellum_card::definition::card(
    "Test Angel",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(4, 4)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::CANT_LOSE_GAME),
            when: When::AsUsual,
        })])],
);

/// "{0}: Each opponent chooses gold or grief. For each player who chose gold, you and that player
/// each gain 1 life. Each player who chose grief loses 5 life."
static BAZAAR: CardDef = vellum_card::definition::card(
    "Test Bazaar",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::activated(Cost::NONE).effect(&Effect::collect_options(
                Players::EachOpponent,
                Players::EachOpponent,
                &["gold", "grief"],
                &[
                    for_each_player(FIRST, &gain_life(Players::YouAndThatPlayer, 1)),
                    lose_life(SECOND, 5),
                ],
            )),
        ])],
);

/// "{0}: For each player, choose friend or foe. Each friend gains 3 life. Each foe loses 2 life."
static TRIBUNAL: CardDef = vellum_card::definition::card(
    "Test Tribunal",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::activated(Cost::NONE).effect(&Effect::collect_options(
                Players::EachPlayer,
                you(),
                &["friend", "foe"],
                &[gain_life(FIRST, 3), lose_life(SECOND, 2)],
            )),
        ])],
);

/// "{0}: Each opponent may rest. Each opponent who doesn't loses 1 life. You gain life equal to one
/// plus the number of opponents who rested this way." Resting gains 4 life.
static INN: CardDef = vellum_card::definition::card(
    "Test Inn",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&sequence(&[
            Effect::collect_options(
                Players::EachOpponent,
                Players::EachOpponent,
                &["rest"],
                &[gain_life(FIRST, 4), lose_life(SECOND, 1)],
            ),
            Effect::GainLife {
                player: you(),
                amount: Amount::Plus(1, &Amount::PlayerCount(FIRST)),
            },
        ]))])],
);

const FIRST: Players = Players::WithNumber(NumberRank::Chose(0));
const SECOND: Players = Players::WithNumber(NumberRank::Chose(1));

/// "While voting, you may vote an additional time."
static SPEAKER: CardDef = vellum_card::definition::card(
    "Test Speaker",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MayVoteAgain,
            when: When::AsUsual,
        })])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &ZERO_ARTIFACT,
    &X_SPELL,
    &ONE_DROP,
    &SIX_DROP,
    &SEASONS,
    &PRODDER,
    &TRISK,
    &ANGEL,
    &BAZAAR,
    &TRIBUNAL,
    &INN,
    &SPEAKER,
]);

const DECK: &Decklist = &[
    (12, LAND.name),
    (2, ZERO_ARTIFACT.name),
    (2, X_SPELL.name),
    (2, ONE_DROP.name),
    (2, SIX_DROP.name),
    (2, SEASONS.name),
    (2, PRODDER.name),
    (2, TRISK.name),
    (2, ANGEL.name),
    (2, BAZAAR.name),
    (2, TRIBUNAL.name),
    (2, INN.name),
    (2, SPEAKER.name),
];

fn two_player() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn offered_objects<L: crate::facade::Layout>(d: &Decision<L>) -> Vec<L::Slot> {
    (0..d.len())
        .filter_map(|i| match d.candidates.option(Choice::at(i)) {
            Some(Opt::Object(slot)) => Some(slot),
            _ => None,
        })
        .collect()
}

fn find_option<L: crate::facade::Layout>(
    d: &Decision<L>,
    mut pred: impl FnMut(Opt<L>) -> bool,
) -> Option<Choice> {
    (0..d.len()).find_map(|i| {
        let choice = Choice::at(i);
        d.candidates
            .option(choice)
            .filter(|&opt| pred(opt))
            .map(|_| choice)
    })
}

fn pass_until_prompt(g: &mut Game) -> Decision<crate::facade::Small> {
    loop {
        let d = g.current();
        if d.kind != DecisionKind::Priority || g.s.stack().is_empty() {
            return d;
        }
        g.choose(Choice::at(0));
    }
}

#[test]
fn seasons_past_zero_picks_puts_itself_on_bottom() {
    let mut g = two_player();
    let land = g.give(g.me, LAND.name, Zone::Graveyard);
    let spell = g.give(g.me, SEASONS.name, Zone::Hand);
    g.pick(cast(spell));
    let d = pass_until_prompt(&mut g);
    let done = find_option(&d, |opt| matches!(opt, Opt::Done)).expect("may pick zero");
    g.choose(done);
    assert_eq!(g.s.object(land).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(spell).zone(), Zone::Library);
}

#[test]
fn seasons_past_excludes_second_zero_mv_and_x_in_graveyard() {
    let mut g = two_player();
    let land = g.give(g.me, LAND.name, Zone::Graveyard);
    let zero = g.give(g.me, ZERO_ARTIFACT.name, Zone::Graveyard);
    let x_card = g.give(g.me, X_SPELL.name, Zone::Graveyard);
    let one = g.give(g.me, ONE_DROP.name, Zone::Graveyard);
    let six = g.give(g.me, SIX_DROP.name, Zone::Graveyard);
    let spell = g.give(g.me, SEASONS.name, Zone::Hand);
    g.pick(cast(spell));

    // Picking the land (MV 0) removes both the {0} artifact and the {X} spell.
    let d = pass_until_prompt(&mut g);
    let offered = offered_objects(&d);
    assert!(offered.contains(&land));
    assert!(offered.contains(&zero));
    assert!(offered.contains(&x_card));
    g.pick(Opt::Object(land));

    let d = pass_until_prompt(&mut g);
    let offered = offered_objects(&d);
    assert!(
        !offered.contains(&zero) && !offered.contains(&x_card),
        "zero-cost and X cards share MV 0 with a land"
    );
    assert!(offered.contains(&one) && offered.contains(&six));
    g.pick(Opt::Object(one));

    let _d = pass_until_prompt(&mut g);
    g.pick(Opt::Object(six));
    // All remaining graveyard cards share MV 0 with the land, so resolution completes.
    assert_eq!(g.s.object(land).zone(), Zone::Hand);
    assert_eq!(g.s.object(one).zone(), Zone::Hand);
    assert_eq!(g.s.object(six).zone(), Zone::Hand);
    assert_eq!(g.s.object(zero).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(x_card).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(spell).zone(), Zone::Library);
}

struct Pod {
    t: GameTable,
    s: State<Large>,
    x: Scratch<Large>,
}

impl Pod {
    fn new(seats: usize) -> Self {
        let decks = vec![DECK; seats];
        let sideboards: Vec<&Decklist> = vec![&[]; seats];
        let t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &decks, &sideboards).unwrap();
        let mut s = State::<Large>::deal(&t, 3, Profile::EXACT).unwrap();
        s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
        Self {
            t,
            s,
            x: Scratch::recording(),
        }
    }

    fn put(&mut self, owner: Seat, name: &str, zone: Zone) -> Slot {
        let cards = self.s.zone(ZoneKey::Of(owner, Zone::Library))
            | self.s.zone(ZoneKey::Of(owner, Zone::Hand))
            | self.s.zone(ZoneKey::Of(owner, Zone::Exile));
        let slot = crate::fixture_slots(cards)
            .find(|&slot| self.s.definition_name(&self.t, slot) == name)
            .expect("card of that name");
        self.s
            .move_object(&mut Sink::off(), slot, zone, Place::Top)
            .unwrap();
        crate::facade::rederive(&mut self.s, &self.t).unwrap();
        slot
    }

    fn clear_library(&mut self, player: Seat) {
        let rest: Vec<Slot> = self.s.library(player).to_vec();
        for slot in rest {
            self.s
                .move_object(&mut Sink::off(), slot, Zone::Exile, Place::Top)
                .unwrap();
        }
    }

    fn step(&mut self) -> Step<Large> {
        next(&mut self.s, &self.t, &mut self.x, &mut Replay)
    }

    fn choose(&mut self, c: Choice) {
        apply(&mut self.s, &self.t, &mut self.x, &mut Replay, c);
    }

    fn activate(&mut self, source: Slot) {
        let d = match self.step() {
            Step::Decide(d) => d,
            Step::Over(o) => panic!("unexpected game over: {o:?}"),
        };
        let choice = find_option(
            &d,
            |opt| matches!(opt, Opt::Activate { slot: s, .. } if s == source),
        )
        .expect("activate option");
        self.choose(choice);
    }
}

#[test]
fn sin_prodder_empty_library_asks_no_opponent() {
    let mut g = Pod::new(3);
    let prodder = g.put(Seat::P0, PRODDER.name, Zone::Battlefield);
    g.clear_library(Seat::P0);
    g.activate(prodder);
    let mut asked = false;
    while !g.s.stack().is_empty() {
        match g.step() {
            Step::Decide(d) if d.kind == DecisionKind::Priority => g.choose(Choice::at(0)),
            Step::Decide(_) => {
                asked = true;
                break;
            }
            Step::Over(_) => break,
        }
    }
    assert!(!asked, "empty library must not ask any opponent");
}

#[test]
fn sin_prodder_second_opponent_accepts_and_all_decline() {
    // Second opponent (P2) accepts after P1 declines.
    let mut g = Pod::new(3);
    let prodder = g.put(Seat::P0, PRODDER.name, Zone::Battlefield);
    g.clear_library(Seat::P0);
    let top = g.put(Seat::P0, SIX_DROP.name, Zone::Library);
    g.activate(prodder);
    let mut offers = Vec::new();
    while !g.s.stack().is_empty() {
        match g.step() {
            Step::Decide(d) if d.kind == DecisionKind::Priority => g.choose(Choice::at(0)),
            Step::Decide(d) => {
                offers.push(d.player);
                let target = if d.player == Seat::new(2) {
                    Opt::Yes
                } else {
                    Opt::No
                };
                let choice = find_option(&d, |o| o == target).expect("yes/no option");
                g.choose(choice);
            }
            Step::Over(_) => break,
        }
    }
    assert_eq!(offers, vec![Seat::new(1), Seat::new(2)]);
    assert_eq!(g.s.object(top).zone(), Zone::Graveyard);
    assert_eq!(g.s.player(Seat::new(1)).life(), 20);
    assert_eq!(g.s.player(Seat::new(2)).life(), 14);

    // All opponents decline -> card goes to controller's hand.
    let mut g = Pod::new(3);
    let prodder = g.put(Seat::P0, PRODDER.name, Zone::Battlefield);
    g.clear_library(Seat::P0);
    let top = g.put(Seat::P0, SIX_DROP.name, Zone::Library);
    g.activate(prodder);
    while !g.s.stack().is_empty() {
        match g.step() {
            Step::Decide(d) if d.kind == DecisionKind::Priority => g.choose(Choice::at(0)),
            Step::Decide(d) => {
                let no = find_option(&d, |o| o == Opt::No).expect("no option");
                g.choose(no);
            }
            Step::Over(_) => break,
        }
    }
    assert_eq!(g.s.object(top).zone(), Zone::Hand);
    assert_eq!(g.s.player(Seat::new(1)).life(), 20);
    assert_eq!(g.s.player(Seat::new(2)).life(), 20);
}

fn run_trisk(lives: [i32; 2], mode: usize, protect: Option<Seat>) -> Pod {
    let mut g = Pod::new(2);
    let trisk = g.put(Seat::P0, TRISK.name, Zone::Battlefield);
    if let Some(p) = protect {
        g.put(p, ANGEL.name, Zone::Battlefield);
    }
    g.s.board().set_life(Seat::P0, lives[0].into());
    g.s.board().set_life(Seat::new(1), lives[1].into());
    g.activate(trisk);
    loop {
        match g.step() {
            Step::Decide(d) if d.kind == DecisionKind::Mode => {
                g.choose(Choice::at(mode));
            }
            Step::Decide(d) if d.kind == DecisionKind::Priority => {
                if g.s.stack().is_empty() {
                    break;
                }
                g.choose(Choice::at(0));
            }
            Step::Decide(_) => g.choose(Choice::at(0)),
            Step::Over(_) => break,
        }
    }
    g
}

#[test]
fn triskaidekaphobia_draw_protected_and_both_modes() {
    // Both at 13 -> simultaneous draw in both modes.
    for mode in [0, 1] {
        let g = run_trisk([13, 13], mode, None);
        assert_eq!(g.s.outcome(), Some(Outcome::Draw));
    }

    // Protected player at 13 does not lose and gains/loses 1 life.
    let g = run_trisk([13, 10], 0, Some(Seat::P0));
    assert_eq!(g.s.outcome(), None);
    assert_eq!(g.s.player(Seat::P0).life(), 14);
    assert_eq!(g.s.player(Seat::new(1)).life(), 11);

    let g = run_trisk([13, 10], 1, Some(Seat::P0));
    assert_eq!(g.s.outcome(), None);
    assert_eq!(g.s.player(Seat::P0).life(), 12);
    assert_eq!(g.s.player(Seat::new(1)).life(), 9);

    // Opponent at 13 loses before controller at 1 loses 1 life in mode 1.
    let g = run_trisk([1, 13], 1, None);
    assert_eq!(g.s.outcome(), Some(Outcome::Win(Seat::P0)));
}

const SEATS: [Seat; 3] = [Seat::P0, Seat::P1, Seat::P2];

impl Pod {
    /// P0's first main phase with three players, with the ability of `source`, which P0 controls,
    /// resolving. P1 controls the Speaker, whose additional votes no answer here is.
    fn asking(source: &str) -> Pod {
        let mut g = Pod::new(3);
        let slot = g.put(Seat::P0, source, Zone::Battlefield);
        g.put(Seat::P1, SPEAKER.name, Zone::Battlefield);
        g.answer(Opt::Activate {
            slot,
            ability: crate::facade::card::ObjectAbility::own(0),
        });
        while g.question().kind == DecisionKind::Priority && !g.s.stack().is_empty() {
            g.answer(Opt::Pass);
        }
        g
    }

    fn question(&mut self) -> Decision<Large> {
        match self.step() {
            Step::Decide(d) => d,
            Step::Over(o) => panic!("the game ended: {o:?}"),
        }
    }

    fn answer(&mut self, wanted: Opt<Large>) {
        let d = self.question();
        let choice = find_option(&d, |option| option == wanted);
        self.choose(choice.unwrap_or_else(|| panic!("no {wanted:?} in {d:?}")));
    }

    /// Answers with the option at `place` as `player`, who is asked for one of two, for the player in
    /// `about` if the answer is for someone.
    fn chooses(&mut self, player: Seat, about: Option<Seat>, place: u8) {
        let d = self.question();
        assert_eq!((d.prompt.purpose, d.player), (Purpose::OneOf, player));
        assert_eq!(d.len(), 2, "two options and no additional vote: {d:?}");
        let count = about.map_or(0, |seat| u16::from(seat.get()) + 1);
        assert_eq!(d.prompt.count, count);
        self.answer(Opt::Number(place.into()));
    }

    /// The life totals once the ability has resolved.
    fn life_after(&mut self) -> [i64; 3] {
        let d = self.question();
        assert_eq!(d.kind, DecisionKind::Priority, "{d:?}");
        SEATS.map(|player| vellum_kernel::Number::to_i64(self.s.player(player).life()))
    }
}

/// CR 101.4, CR 608.2c: every opponent chooses before anything is done, and then each option is
/// done for the players who chose it. One that two players chose is done for both.
#[test]
fn a_reward_that_two_opponents_choose_is_given_for_each() {
    for (answers, expected) in [
        ([0, 0], [22, 21, 21]),
        ([0, 1], [21, 21, 15]),
        ([1, 0], [21, 15, 21]),
        ([1, 1], [20, 15, 15]),
    ] {
        let mut g = Pod::asking(BAZAAR.name);
        g.chooses(Seat::P1, None, answers[0]);
        let life = SEATS.map(|player| vellum_kernel::Number::to_i64(g.s.player(player).life()));
        assert_eq!(life, [20; 3], "nothing is done before the last choice");
        g.chooses(Seat::P2, None, answers[1]);
        assert_eq!(g.life_after(), expected, "{answers:?}");
    }
}

/// The controller answers for every player, themselves first on their own turn, and is told whom each
/// answer is for.
#[test]
fn the_controller_chooses_friend_or_foe_for_each_player() {
    let mut g = Pod::asking(TRIBUNAL.name);
    for (about, answer) in SEATS.into_iter().zip([1, 0, 1]) {
        g.chooses(Seat::P0, Some(about), answer);
    }
    // Each answer is told of the player it is about, not of the one who gave it.
    let told: Vec<(Seat, &str)> = (g.x.events.drain())
        .filter_map(|event| match event {
            crate::facade::replacement::event::Event::Voted { player, option } => {
                Some((player, option))
            }
            _ => None,
        })
        .collect();
    let said = [(Seat::P0, "foe"), (Seat::P1, "friend"), (Seat::P2, "foe")];
    assert_eq!(told, said);
    assert_eq!(g.life_after(), [18, 23, 18]);
}

/// The players who accepted are counted after what each answer does, and only the others lose life.
#[test]
fn each_opponent_who_declines_is_told_apart_from_those_who_accept() {
    for (answers, expected) in [
        ([true, true], [23, 24, 24]),
        ([false, true], [22, 19, 24]),
        ([false, false], [21, 19, 19]),
    ] {
        let mut g = Pod::asking(INN.name);
        for (player, accepts) in [Seat::P1, Seat::P2].into_iter().zip(answers) {
            let d = g.question();
            assert_eq!((d.prompt.purpose, d.player), (Purpose::May, player));
            g.answer(if accepts { Opt::Yes } else { Opt::No });
        }
        assert_eq!(g.life_after(), expected, "{answers:?}");
    }
}

/// A player who leaves while the others choose (see CR 800.4a) has no answer, and the game goes on.
#[test]
fn a_player_who_leaves_while_others_choose_is_given_nothing() {
    let mut g = Pod::asking(BAZAAR.name);
    g.chooses(Seat::P1, None, 0);
    concede(&mut g.s, &g.t, &mut g.x, Seat::P2);
    if g.question().kind != DecisionKind::Priority {
        g.chooses(Seat::P1, None, 0);
    }
    assert_eq!(g.life_after()[..2], [21, 21]);
}

/// The answer given for a player who then leaves is not taken for the next player, whom the same
/// question is asked about once the ability starts over.
#[test]
fn an_answer_for_a_player_who_left_is_not_given_to_another() {
    let mut g = Pod::asking(TRIBUNAL.name);
    g.chooses(Seat::P0, Some(Seat::P0), 0);
    g.chooses(Seat::P0, Some(Seat::P1), 1);
    concede(&mut g.s, &g.t, &mut g.x, Seat::P1);
    g.chooses(Seat::P0, Some(Seat::P2), 0);
    let life = g.life_after();
    assert_eq!((life[0], life[2]), (23, 23));
}

/// Choosing creatures with different powers: one for each power, or any number of them.
mod powers {
    use super::*;
    use vellum_card::effect::build::{destroy, except_those, modify, permanents};
    use vellum_card::{CostPart, Duration, Keywords, Modification, Objects};

    const CREATURES: Filter = Filter::Types(Types::CREATURE);

    macro_rules! creature {
        ($name:ident, $text:literal, $power:literal) => {
            static $name: CardDef = vellum_card::definition::card(
                $text,
                &[Face::EMPTY
                    .types(Types::CREATURE)
                    .power_toughness($power, 9)],
            );
        };
    }
    creature!(LOW, "Test Minus One", -1);
    creature!(TWO, "Test Two", 2);
    creature!(THREE, "Test Three", 3);

    static JUDGE: CardDef = vellum_card::definition::card(
        "Test Judge",
        &[Face::EMPTY
            .types(Types::ARTIFACT)
            .abilities(&[Ability::activated(Cost::NONE).effect(&sequence(&[
                Effect::ChooseCards {
                    player: you(),
                    among: permanents(CREATURES),
                    count: Amount::Fixed(u8::MAX),
                    limit: PickLimit::OnePerValue(Quality::Power),
                    prompt: Prompt::new(Purpose::Choose),
                },
                destroy(except_those(&permanents(CREATURES))),
            ]))])],
    );
    static VANGUARD: CardDef = vellum_card::definition::card(
        "Test Banner",
        &[Face::EMPTY
            .types(Types::ARTIFACT)
            .abilities(&[Ability::activated(Cost::NONE).effect(&sequence(&[
                vellum_card::effect::build::choose_distinct(
                    you(),
                    permanents(CREATURES),
                    Quality::Power,
                    Prompt::new(Purpose::Choose),
                ),
                modify(
                    Objects::Those,
                    &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                    Duration::EndOfTurn,
                ),
            ]))])],
    );

    static ZEAL: CardDef = vellum_card::definition::card(
        "Test Zeal",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .power_toughness(5, 5)
            .abilities(&[
                Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&sequence(&[
                    vellum_card::effect::build::choose_distinct(
                        you(),
                        permanents(CREATURES),
                        Quality::Power,
                        Prompt::new(Purpose::Choose),
                    ),
                    modify(
                        Objects::Those,
                        &[Modification::plus_pt_by(
                            &Amount::Power(Objects::This),
                            &Amount::Power(Objects::This),
                        )],
                        Duration::EndOfTurn,
                    ),
                ])),
            ])],
    );

    static CARDS: CardTable =
        CardTable::new(&[&LAND, &LOW, &TWO, &THREE, &JUDGE, &VANGUARD, &ZEAL]);
    const DECK: &Decklist = &[
        (12, LAND.name),
        (6, LOW.name),
        (6, TWO.name),
        (6, THREE.name),
        (2, JUDGE.name),
        (2, VANGUARD.name),
        (2, ZEAL.name),
    ];

    fn pod() -> Pod {
        let decks = vec![DECK; 3];
        let sideboards: Vec<&Decklist> = vec![&[]; 3];
        let t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &decks, &sideboards).unwrap();
        let mut s = State::<Large>::deal(&t, 3, Profile::EXACT).unwrap();
        s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
        Pod {
            t,
            s,
            x: Scratch::recording(),
        }
    }

    /// The next question that isn't priority, or `None` once the stack is empty.
    fn question(g: &mut Pod) -> Option<Decision<Large>> {
        loop {
            match g.step() {
                Step::Decide(d) if d.kind != DecisionKind::Priority => return Some(d),
                Step::Decide(_) if g.s.stack().is_empty() => return None,
                Step::Decide(_) => g.choose(Choice::at(0)),
                Step::Over(o) => panic!("unexpected game over: {o:?}"),
            }
        }
    }

    /// The objects a pick offers: a pick that must be taken lists them as objects, and one that
    /// may end as options beside the end.
    fn offered(d: &Decision<Large>) -> Vec<Slot> {
        (0..d.len())
            .filter_map(|i| {
                let c = Choice::at(i);
                (d.candidates.object(c)).or_else(|| match d.candidates.option(c) {
                    Some(Opt::Object(slot)) => Some(slot),
                    _ => None,
                })
            })
            .collect()
    }

    fn pick(g: &mut Pod, d: &Decision<Large>, slot: Slot) {
        let at = (0..d.len()).map(Choice::at).find(|&c| {
            d.candidates.object(c) == Some(slot)
                || d.candidates.option(c) == Some(Opt::Object(slot))
        });
        g.choose(at.expect("offered"));
    }

    fn ends(d: &Decision<Large>) -> bool {
        find_option(d, |opt| matches!(opt, Opt::Done)).is_some()
    }

    fn alive(g: &Pod, slot: Slot) -> bool {
        g.s.object(slot).zone() == Zone::Battlefield
    }

    #[test]
    fn one_creature_of_each_shared_power_is_chosen_and_the_rest_destroyed() {
        let mut g = pod();
        let judge = g.put(Seat::P0, JUDGE.name, Zone::Battlefield);
        let low = [Seat::P0, Seat::P1].map(|p| g.put(p, LOW.name, Zone::Battlefield));
        let two = [Seat::P1, Seat::P2].map(|p| g.put(p, TWO.name, Zone::Battlefield));
        let three = g.put(Seat::P2, THREE.name, Zone::Battlefield);
        g.activate(judge);

        // The lone 3 is taken unasked. A -1 and a 2 each have two creatures to choose from,
        // and neither question can be ended.
        let d = question(&mut g).expect("a first choice");
        let shown = offered(&d);
        assert!(!ends(&d) && !shown.contains(&three));
        assert_eq!(shown.len(), 4);
        pick(&mut g, &d, low[1]);

        let d = question(&mut g).expect("a second choice");
        let shown = offered(&d);
        assert!(!ends(&d));
        assert_eq!(shown.len(), 2, "no other -1 power creature is offered");
        assert!(two.iter().all(|slot| shown.contains(slot)));
        pick(&mut g, &d, two[0]);

        assert!(question(&mut g).is_none());
        assert!(alive(&g, low[1]) && alive(&g, two[0]) && alive(&g, three));
        assert!(!alive(&g, low[0]) && !alive(&g, two[1]));
    }

    #[test]
    fn any_number_of_different_powers_may_be_none_and_never_two_of_one() {
        let mut g = pod();
        let banner = g.put(Seat::P0, VANGUARD.name, Zone::Battlefield);
        let two = [Seat::P0, Seat::P1].map(|p| g.put(p, TWO.name, Zone::Battlefield));
        let three = g.put(Seat::P2, THREE.name, Zone::Battlefield);
        g.activate(banner);

        let d = question(&mut g).expect("a choice");
        assert!(ends(&d), "choosing none is allowed");
        pick(&mut g, &d, two[1]);
        let d = question(&mut g).expect("another choice");
        assert_eq!(offered(&d), [three]);
        let done = find_option(&d, |opt| matches!(opt, Opt::Done)).expect("may end");
        g.choose(done);
        assert!(question(&mut g).is_none());

        let strikes = |slot| g.s.keywords(&g.t, slot).contains(Keywords::DOUBLE_STRIKE);
        assert!(strikes(two[1]));
        assert!(!strikes(two[0]) && !strikes(three));
    }

    #[test]
    fn a_source_that_left_still_gives_the_power_it_had() {
        let mut g = pod();
        let zeal = g.put(Seat::P0, ZEAL.name, Zone::Battlefield);
        let two = g.put(Seat::P1, TWO.name, Zone::Battlefield);
        // A free ability to hold priority with, so the game stays in this turn once the
        // bonus is given.
        g.put(Seat::P0, VANGUARD.name, Zone::Battlefield);
        g.activate(zeal);
        assert!(!alive(&g, zeal), "sacrificed as the cost");

        let d = question(&mut g).expect("a choice");
        pick(&mut g, &d, two);
        assert!(question(&mut g).is_none());
        assert_eq!(g.s.power(&g.t, two), 7);
    }
}
