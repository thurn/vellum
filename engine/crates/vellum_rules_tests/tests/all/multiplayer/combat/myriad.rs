//! Myriad (see CR 702.116a) in games of two to four: which opponents it asks about, what each token
//! attacks, that the tokens enter together without triggering on attacking, and that each
//! resolution exiles its own tokens at end of combat.

use super::*;
use vellum_card::ObjectAbility;
use vellum_card::effect::build::{exile, modify, nth_target, target, target_player};
use vellum_card::{Modification, Replacement, Rewrite, Zone as CardZone};

/// A 2/2 with myriad.
pub(super) static LEGION: CardDef = vellum_card::card(
    "Test Legion",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .abilities(&[Ability::myriad()])
        .power_toughness(2, 2)],
);

/// "{0}: Exile target creature.", "{0}: Target player gains control of target creature." and
/// "{0}: Target creature gains myriad until end of turn." With it P0 always has something to
/// activate, so they are asked for priority while the tokens attack.
pub(super) static TOOLBOX: CardDef = vellum_card::card(
    "Test Toolbox",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::activated(Cost::NONE)
                .targeting(&ANY_CREATURE)
                .effect(&exile(target())),
            Ability::activated(Cost::NONE)
                .targeting(&[TargetSpec::player(), TargetSpec::creature()])
                .effect(&modify(
                    nth_target(1),
                    &[Modification::ControlBy(&target_player())],
                    Duration::Indefinite,
                )),
            Ability::activated(Cost::NONE)
                .targeting(&ANY_CREATURE)
                .effect(&modify(
                    target(),
                    &[Modification::grant(0)],
                    Duration::EndOfTurn,
                )),
        ])
        .grants(&[Ability::myriad()])],
);

/// "If one or more tokens would be created under your control, twice that many are created instead."
pub(super) static DOUBLER: CardDef = vellum_card::card(
    "Test Doubler",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&Replacement::tokens_created(
            Players::You,
            Rewrite::Multiply(2),
        ))])],
);

const EXILE: u8 = 0;
const GIVE: u8 = 1;
const GRANT: u8 = 2;

const DECK: &Decklist = &[
    (30, "Test Land"),
    (2, "Test Bear"),
    (2, "Test Legion"),
    (1, "Test Toolbox"),
    (1, "Test Doubler"),
    (2, "Test Walker"),
];

fn game(seats: usize) -> Pod {
    pod_with(DECK, seats, Seat::P0)
}

impl Pod {
    /// Everyone passes until something other than priority is asked or `left` objects are on the
    /// stack.
    fn pass_down_to(&mut self, left: usize) -> Decision<Large> {
        loop {
            let d = self.decide();
            if d.kind != DecisionKind::Priority || self.s.stack().len() <= left {
                return d;
            }
            self.pick(&d, Opt::Pass);
        }
    }

    /// P0 activates ability `ability` of the Toolbox with the targets given, and it resolves.
    fn use_tool(&mut self, tool: Slot, ability: u8, player: Option<Seat>, creature: Slot) {
        let waiting = self.s.stack().len();
        let d = self.decide();
        let opt = Opt::Activate {
            slot: tool,
            ability: ObjectAbility::own(ability),
        };
        self.pick(&d, opt);
        if let Some(player) = player {
            let d = self.decide();
            self.pick(&d, Opt::Player(player));
        }
        if self.s.stack().len() == waiting {
            let d = self.decide();
            if d.kind == DecisionKind::Target {
                let i = (0..d.len() as u16)
                    .find(|&i| d.candidates.object(Choice(i)) == Some(creature))
                    .expect("the creature is a legal target");
                apply(&mut self.s, &self.t, &mut self.x, &mut Replay, Choice(i));
            }
        }
        self.pass_down_to(waiting);
    }

    /// Answers the one question about a token, which names `opponent` by their seat.
    fn answer_for(&mut self, opponent: Seat, yes: bool) {
        let d = self.pass_down_to(0);
        assert_eq!((d.kind, d.player), (DecisionKind::YesNo, Seat::P0), "{d:?}");
        assert_eq!(usize::from(d.prompt.count), opponent.index() + 1);
        assert!(self.tokens().is_empty(), "none enters before every answer");
        self.pick(&d, if yes { Opt::Yes } else { Opt::No });
    }

    /// The tokens on the battlefield, each with what it attacks.
    fn tokens(&self) -> Vec<(Slot, Option<AttackTarget<Large>>)> {
        (self.s.battlefield().iter())
            .filter(|&&slot| self.s.object(slot).is_token())
            .map(|&slot| (slot, self.s.object(slot).attack_target()))
            .collect()
    }

    fn step(&self) -> TurnStep {
        self.s.turn().step()
    }

    /// Passes until the end of combat step has an ability on the stack.
    fn pass_to_end_of_combat(&mut self) {
        while self.step() != TurnStep::EndOfCombat {
            let d = self.decide();
            let opt = match d.kind {
                DecisionKind::Priority => Opt::Pass,
                DecisionKind::TriggerOrder => Opt::Trigger(0),
                _ => Opt::Done,
            };
            self.pick(&d, opt);
        }
    }
}

/// Each opponent but the defending player is asked about in turn order, and the tokens enter
/// together, tapped, each attacking its own opponent. They were not declared as attackers, so their
/// own myriad does not trigger. All are exiled at end of combat.
#[test]
fn a_token_attacks_each_other_opponent() {
    let mut g = game(4);
    let legion = g.put(Seat::P0, "Test Legion");
    g.put(Seat::P0, "Test Toolbox");
    g.attack(&[(legion, Seat::P2)]);
    g.answer_for(Seat::P1, true);
    g.answer_for(Seat::P3, true);
    let _ = g.decide();
    let tokens = g.tokens();
    let attacked: Vec<_> = tokens.iter().filter_map(|&(_, attacks)| attacks).collect();
    assert_eq!(
        attacked,
        [Seat::P1, Seat::P3].map(AttackTarget::Player),
        "each its own opponent"
    );
    for &(token, _) in &tokens {
        assert!(g.s.object(token).is_tapped());
        assert_eq!(g.s.definition_name(&g.t, token), "Test Legion");
    }
    assert!(g.s.stack().is_empty(), "their own myriad does not trigger");
    g.pass_to_end_of_combat();
    g.pass_down_to(0);
    assert!(g.tokens().is_empty());
    assert!(g.s.object(legion).on_battlefield());
}

/// The token of an opponent with a planeswalker may attack either, and no other player.
#[test]
fn a_token_may_attack_a_planeswalker_of_its_opponent() {
    let mut g = game(4);
    let legion = g.put(Seat::P0, "Test Legion");
    g.put(Seat::P0, "Test Toolbox");
    let walker = g.enter(Seat::P3, "Test Walker");
    g.enter(Seat::P2, "Test Walker");
    g.attack(&[(legion, Seat::P2)]);
    g.answer_for(Seat::P1, false);
    g.answer_for(Seat::P3, true);
    let aim = g.decide();
    assert_eq!(aim.kind, DecisionKind::AttackTarget);
    let offered: Vec<_> = aim.candidates.options().collect();
    assert_eq!(
        offered,
        [Opt::AttackPlayer(Seat::P3), Opt::Defender(Some(walker))]
    );
    g.pick(&aim, Opt::Defender(Some(walker)));
    let _ = g.decide();
    let attacked: Vec<_> = g.tokens().iter().map(|&(_, attacks)| attacks).collect();
    assert_eq!(attacked, [Some(AttackTarget::Planeswalker(walker))]);
}

/// A creature that attacks a planeswalker has its controller as the defending player.
#[test]
fn the_controller_of_an_attacked_planeswalker_is_the_defending_player() {
    let mut g = game(3);
    let legion = g.put(Seat::P0, "Test Legion");
    g.put(Seat::P0, "Test Toolbox");
    let walker = g.enter(Seat::P2, "Test Walker");
    let d = g.pass_until(DecisionKind::Attacker);
    g.pick(&d, Opt::attack(legion));
    let aim = g.decide();
    g.pick(&aim, Opt::Defender(Some(walker)));
    g.answer_for(Seat::P1, true);
    let _ = g.decide();
    let attacked: Vec<_> = g.tokens().iter().map(|&(_, attacks)| attacks).collect();
    assert_eq!(attacked, [Some(AttackTarget::Player(Seat::P1))]);
}

/// With no opponent but the defending player nothing is asked, and declining makes nothing that
/// would be exiled.
#[test]
fn nothing_happens_with_no_other_opponent_or_no_token() {
    let mut g = game(2);
    let legion = g.put(Seat::P0, "Test Legion");
    let d = g.pass_until(DecisionKind::Attacker);
    g.pick(&d, Opt::attack(legion));
    let d = g.pass_down_to(0);
    assert_eq!(d.kind, DecisionKind::Priority);
    assert!(g.tokens().is_empty() && g.s.delayed().is_empty());

    let mut g = game(3);
    let legion = g.put(Seat::P0, "Test Legion");
    g.attack(&[(legion, Seat::P1)]);
    g.answer_for(Seat::P2, false);
    let _ = g.decide();
    assert!(g.tokens().is_empty() && g.s.delayed().is_empty());
}

/// CR 608.2h: a creature that has left is copied as it last existed, and the player it was
/// attacking is still the defending player. A token that another player controls at end of combat
/// is exiled all the same.
#[test]
fn a_departed_creature_is_copied_and_a_stolen_token_is_exiled() {
    let mut g = game(3);
    let legion = g.put(Seat::P0, "Test Legion");
    let tool = g.put(Seat::P0, "Test Toolbox");
    g.attack(&[(legion, Seat::P1)]);
    g.use_tool(tool, EXILE, None, legion);
    assert_eq!(g.s.object(legion).zone(), CardZone::Exile);
    g.answer_for(Seat::P2, true);
    let _ = g.decide();
    let [(token, attacks)] = g.tokens()[..] else {
        panic!("one token");
    };
    assert_eq!(attacks, Some(AttackTarget::Player(Seat::P2)));
    assert_eq!(g.s.definition_name(&g.t, token), "Test Legion");
    g.use_tool(tool, GIVE, Some(Seat::P1), token);
    assert_eq!(g.s.controller(token), Seat::P1);
    g.pass_to_end_of_combat();
    g.pass_down_to(0);
    assert!(g.tokens().is_empty());
}

/// A creature with two instances, one of its own and one an effect gave it, triggers twice
/// (CR 702.116b). The one that was given is no copiable value, so the tokens have one. Each
/// resolution exiles its own tokens.
#[test]
fn two_instances_each_make_and_exile_their_own_tokens() {
    let mut g = game(3);
    let legion = g.put(Seat::P0, "Test Legion");
    let tool = g.put(Seat::P0, "Test Toolbox");
    let _ = g.pass_until(DecisionKind::Priority);
    g.use_tool(tool, GRANT, None, legion);
    g.attack(&[(legion, Seat::P1)]);
    let mut asked = 0;
    loop {
        let d = g.decide();
        match d.kind {
            DecisionKind::YesNo => {
                asked += 1;
                g.pick(&d, Opt::Yes);
            }
            DecisionKind::Priority if g.s.stack().is_empty() => break,
            DecisionKind::Priority => g.pick(&d, Opt::Pass),
            // The order of the two triggers.
            _ => apply(&mut g.s, &g.t, &mut g.x, &mut Replay, Choice(0)),
        }
    }
    assert_eq!(asked, 2);
    let tokens = g.tokens();
    assert_eq!(tokens.len(), 2);
    for &(token, attacks) in &tokens {
        assert_eq!(attacks, Some(AttackTarget::Player(Seat::P2)));
        assert_eq!(g.s.abilities(&g.t, token).count(), 1, "the printed one");
    }
    assert_eq!(g.s.delayed().len(), 2);
    g.pass_to_end_of_combat();
    g.pass_down_to(1);
    assert_eq!(g.tokens().len(), 1, "the first exiles its own token alone");
    g.pass_down_to(0);
    assert!(g.tokens().is_empty());
}

/// Myriad that an effect gives until end of turn works on a creature that has none, and its token
/// has none.
#[test]
fn granted_myriad_copies_the_creature_without_it() {
    let mut g = game(3);
    let bear = g.put(Seat::P0, "Test Bear");
    let tool = g.put(Seat::P0, "Test Toolbox");
    g.use_tool(tool, GRANT, None, bear);
    g.attack(&[(bear, Seat::P2)]);
    g.answer_for(Seat::P1, true);
    let _ = g.decide();
    let [(token, attacks)] = g.tokens()[..] else {
        panic!("one token");
    };
    assert_eq!(attacks, Some(AttackTarget::Player(Seat::P1)));
    assert_eq!(g.s.definition_name(&g.t, token), "Test Bear");
    assert_eq!(g.s.abilities(&g.t, token).count(), 0);
}

/// An effect that doubles the tokens gives each opponent two, and each token of an opponent with a
/// planeswalker is aimed separately.
#[test]
fn doubled_tokens_are_shared_out_and_aimed_one_by_one() {
    let mut g = game(4);
    let legion = g.put(Seat::P0, "Test Legion");
    g.put(Seat::P0, "Test Toolbox");
    g.put(Seat::P0, "Test Doubler");
    let walker = g.enter(Seat::P3, "Test Walker");
    g.attack(&[(legion, Seat::P2)]);
    g.answer_for(Seat::P1, true);
    g.answer_for(Seat::P3, true);
    for target in [Opt::AttackPlayer(Seat::P3), Opt::Defender(Some(walker))] {
        let aim = g.decide();
        assert_eq!(aim.kind, DecisionKind::AttackTarget);
        g.pick(&aim, target);
    }
    let _ = g.decide();
    let tokens = g.tokens();
    let attacking = |target| tokens.iter().filter(|t| t.1 == Some(target)).count();
    assert_eq!(attacking(AttackTarget::Player(Seat::P1)), 2);
    assert_eq!(attacking(AttackTarget::Player(Seat::P3)), 1);
    assert_eq!(attacking(AttackTarget::Planeswalker(walker)), 1);
    g.pass_to_end_of_combat();
    g.pass_down_to(0);
    assert!(g.tokens().is_empty());
}
