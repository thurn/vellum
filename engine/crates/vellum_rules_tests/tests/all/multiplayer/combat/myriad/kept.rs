//! "Triggered abilities you control can't cause you to sacrifice or exile creature tokens you
//! control" ([`Governed::ProtectTokensFromOwnTriggers`]) and the tokens that myriad exiles at end of
//! combat (see CR 702.116a): whose triggers and whose tokens it is about, and that activated
//! abilities, costs and nontoken creatures are left alone.

use super::*;
use vellum_card::effect::build::{each_player, sacrifice_chosen, sequence};

const A_CREATURE: Filter = Filter::Types(Types::CREATURE);
const EVERY_CREATURE_TOKEN: Objects = permanents(Filter::All(&[Filter::Token, A_CREATURE]));

/// A 2/2 that says it.
pub static KEEPER: CardDef = vellum_card::card(
    "Test Myriad Keeper",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::ProtectTokensFromOwnTriggers,
            when: When::AsUsual,
        })])
        .power_toughness(2, 2)],
);

/// "At the beginning of your end step, exile all creature tokens. Then each player sacrifices a
/// creature of their choice."
pub static FEEDER: CardDef = vellum_card::card(
    "Test Feeder",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
                exile(EVERY_CREATURE_TOKEN),
                sacrifice_chosen(each_player(), A_CREATURE, 1),
            ])),
        ])],
);

/// "Sacrifice a creature: Draw no cards."
pub static ALTAR: CardDef = vellum_card::card(
    "Test Altar",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::of(
            vellum_card::ManaCost::NONE,
            &[vellum_card::CostPart::sacrifice(A_CREATURE)],
        ))
        .effect(&vellum_card::effect::build::draw(you(), 0))])],
);

const DECK: &Decklist = &[
    (30, "Test Land"),
    (2, "Test Legion"),
    (1, "Test Toolbox"),
    (2, "Test Myriad Keeper"),
    (1, "Test Feeder"),
    (1, "Test Altar"),
];

fn game(seats: usize) -> Pod {
    pod_with(DECK, seats, Seat::P0)
}

impl Pod {
    /// P0 attacks P1 with `legion`, and the token that attacks each other opponent is made.
    fn multiply(&mut self, legion: Slot) -> Vec<Slot> {
        self.attack(&[(legion, Seat::P1)]);
        loop {
            let d = self.decide();
            match d.kind {
                DecisionKind::YesNo => self.pick(&d, Opt::Yes),
                DecisionKind::Priority if self.s.stack().is_empty() => break,
                DecisionKind::Priority => self.pick(&d, Opt::Pass),
                // The order of two triggers.
                _ => apply(&mut self.s, &self.t, &mut self.x, &mut Replay, Choice(0)),
            }
        }
        self.tokens().into_iter().map(|(token, _)| token).collect()
    }
}

/// The delayed trigger is put on the stack and resolves, and the token stays.
#[test]
fn a_kept_token_outlives_its_exile() {
    let mut g = game(3);
    let legion = g.put(Seat::P0, "Test Legion");
    g.put(Seat::P0, "Test Toolbox");
    g.put(Seat::P0, "Test Myriad Keeper");
    let tokens = g.multiply(legion);
    assert_eq!(tokens.len(), 1);
    g.pass_to_end_of_combat();
    assert_eq!(g.s.stack().len(), 1, "it triggers all the same");
    g.pass_down_to(0);
    assert_eq!(g.tokens().len(), 1);
    assert!(g.s.delayed().is_empty(), "and does not trigger again");
}

/// Each of two instances of myriad exiles nothing.
#[test]
fn the_tokens_of_two_instances_are_kept() {
    let mut g = game(3);
    let legion = g.put(Seat::P0, "Test Legion");
    let tool = g.put(Seat::P0, "Test Toolbox");
    g.put(Seat::P0, "Test Myriad Keeper");
    let _ = g.pass_until(DecisionKind::Priority);
    g.use_tool(tool, GRANT, None, legion);
    assert_eq!(g.multiply(legion).len(), 2);
    g.pass_to_end_of_combat();
    g.pass_down_to(1);
    assert_eq!(g.tokens().len(), 2, "after the first exile");
    g.pass_down_to(0);
    assert_eq!(g.tokens().len(), 2, "after the second");
    assert!(g.s.stack().is_empty() && g.s.delayed().is_empty());
}

/// "You control": an opponent's Keeper keeps none of P0's tokens.
#[test]
fn another_players_keeper_keeps_nothing_of_yours() {
    let mut g = game(3);
    let legion = g.put(Seat::P0, "Test Legion");
    g.put(Seat::P0, "Test Toolbox");
    g.put(Seat::P1, "Test Myriad Keeper");
    assert_eq!(g.multiply(legion).len(), 1);
    g.pass_to_end_of_combat();
    g.pass_down_to(0);
    assert!(g.tokens().is_empty());
}

/// A token that another player took is not one its maker controls, and the trigger is not one the
/// new controller does. Neither player's Keeper keeps it.
#[test]
fn a_token_under_another_seat_is_exiled() {
    let mut g = game(3);
    let legion = g.put(Seat::P0, "Test Legion");
    let tool = g.put(Seat::P0, "Test Toolbox");
    g.put(Seat::P0, "Test Myriad Keeper");
    g.put(Seat::P1, "Test Myriad Keeper");
    let tokens = g.multiply(legion);
    g.use_tool(tool, GIVE, Some(Seat::P1), tokens[0]);
    assert_eq!(g.s.controller(tokens[0]), Seat::P1);
    g.pass_to_end_of_combat();
    g.pass_down_to(0);
    assert!(g.tokens().is_empty());
}

/// An activated ability of the same player exiles the token, and a cost may sacrifice it.
#[test]
fn activated_abilities_and_costs_still_take_a_token() {
    let mut g = game(4);
    let legion = g.put(Seat::P0, "Test Legion");
    let tool = g.put(Seat::P0, "Test Toolbox");
    let altar = g.put(Seat::P0, "Test Altar");
    g.put(Seat::P0, "Test Myriad Keeper");
    let tokens = g.multiply(legion);
    assert_eq!(tokens.len(), 2);
    g.use_tool(tool, EXILE, None, tokens[0]);
    assert_eq!(g.tokens().len(), 1);
    let d = g.decide();
    let opt = Opt::Activate {
        slot: altar,
        ability: ObjectAbility::own(0),
    };
    g.pick(&d, opt);
    let d = g.decide();
    let i = (0..d.len() as u16)
        .find(|&i| d.candidates.object(Choice(i)) == Some(tokens[1]))
        .expect("the token can pay the cost");
    apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(i));
    assert!(g.tokens().is_empty());
}

/// A trigger that exiles every creature token leaves those of its controller. Told to sacrifice a
/// creature, that player is offered no token.
#[test]
fn a_trigger_takes_the_tokens_of_others_and_no_token_of_its_controller() {
    let mut g = game(4);
    let legion = g.put(Seat::P0, "Test Legion");
    let tool = g.put(Seat::P0, "Test Toolbox");
    let keeper = g.put(Seat::P0, "Test Myriad Keeper");
    g.put(Seat::P0, "Test Feeder");
    let tokens = g.multiply(legion);
    assert_eq!(tokens.len(), 2);
    g.use_tool(tool, GIVE, Some(Seat::P2), tokens[1]);
    let d = loop {
        let d = g.decide();
        match d.kind {
            DecisionKind::Priority => g.pick(&d, Opt::Pass),
            DecisionKind::Blocker => g.pick(&d, Opt::Done),
            _ => break d,
        }
    };
    assert_eq!((g.step(), d.player), (TurnStep::End, Seat::P0), "{d:?}");
    let mut offered: Vec<_> = (0..d.len() as u16)
        .filter_map(|i| d.candidates.object(Choice(i)))
        .collect();
    offered.sort_unstable();
    let mut creatures = vec![legion, keeper];
    creatures.sort_unstable();
    assert_eq!(offered, creatures);
    let left: Vec<_> = g.tokens().into_iter().map(|(token, _)| token).collect();
    assert_eq!(left, [tokens[0]]);
}
