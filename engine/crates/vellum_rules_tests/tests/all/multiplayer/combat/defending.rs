//! The defending player that an ability of, or about, an attacking creature names (CR 508.5a),
//! in a game with several players to attack: in triggers on any one creature's attack or block,
//! and in the condition of a static ability about the creature's own attack.

use super::*;
use vellum_card::effect::build::{
    defending_player, destroy, lose_life, permanents_controlled_by, sequence,
};
use vellum_card::{Comparison, Condition, Subject, Subtype, TriggerEvent};

/// "Defending player controls an Island."
static CONTROLS_ISLAND: Condition = Condition::Compare(
    Amount::Count(&permanents_controlled_by(
        &Players::DefendingPlayer,
        Filter::Subtype(Subtype::Island),
    )),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

static CANT_BE_BLOCKED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BeBlocked(Objects::This),
    when: When::AsUsual,
};
/// "This creature can't be blocked as long as defending player controls an Island."
pub(super) static SPY: CardDef = vellum_card::card(
    "Test Spy",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .abilities(&[Ability::rule_change(&CANT_BE_BLOCKED).only_if(&CONTROLS_ISLAND)])
        .power_toughness(1, 1)],
);

static CANT_ATTACK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Attack(Objects::This),
    when: When::Never,
};
/// "This creature can't attack if defending player controls an Island."
pub(super) static BRAWLER: CardDef = vellum_card::card(
    "Test Brawler",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .abilities(&[Ability::rule_change(&CANT_ATTACK).only_if(&CONTROLS_ISLAND)])
        .power_toughness(4, 4)],
);

/// "Whenever a creature you control attacks, defending player loses 1 life."
pub(super) static HERALD: CardDef = vellum_card::card(
    "Test Herald",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::triggered(&Trigger::of(
            TriggerEvent::Attacks,
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
        ))
        .effect(&lose_life(defending_player(), 1))])],
);

/// "Whenever this creature attacks and isn't blocked, defending player loses 1 life. Destroy
/// all creatures defending player controls."
pub(super) static STINGER: CardDef = vellum_card::card(
    "Test Stinger",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .abilities(&[
            Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED).effect(&sequence(&[
                lose_life(defending_player(), 1),
                destroy(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::DefendingPlayer),
                ]))),
            ])),
        ])
        .power_toughness(0, 1)],
);

/// "Whenever this creature attacks alone, defending player loses 1 life."
pub(super) static LONER: CardDef = vellum_card::card(
    "Test Loner",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .abilities(&[
            Ability::triggered(&Trigger::attacks_alone(Subject::This, Players::You))
                .effect(&lose_life(defending_player(), 1)),
        ])
        .power_toughness(0, 1)],
);

/// How much life each of the first four players has lost.
fn lost(g: &Pod) -> [i64; 4] {
    std::array::from_fn(|i| 20 - g.s.player(Seat::ALL[i]).life().to_i64())
}

/// CR 508.5a: "the appropriate defending player is individually determined for each of those
/// attacking creatures." Of two Spies, P1, who controls an Island, can't block the one attacking
/// them, and P3 can, whatever P1 controls.
#[test]
fn a_creature_cant_be_blocked_while_the_player_it_attacks_controls() {
    let mut g = pod(4);
    let at_p1 = g.put(Seat::P0, "Test Spy");
    let at_p3 = g.put(Seat::P0, "Test Spy");
    g.put(Seat::P1, "Test Isle");
    g.put(Seat::P1, "Test Bear");
    let bear = g.put(Seat::P3, "Test Bear");
    g.attack(&[(at_p1, Seat::P1), (at_p3, Seat::P3)]);
    let d = g.pass_until(DecisionKind::Blocker);
    assert_eq!(d.player, Seat::P3, "P1 has nothing they can block");
    assert!(d.candidates.options().any(|o| o == Opt::Block(bear)));
}

/// The controller of the planeswalker a creature attacks is the defending player.
#[test]
fn the_defending_player_controls_the_planeswalker_attacked() {
    for (owner, blockable) in [(Seat::P1, false), (Seat::P2, true)] {
        let mut g = pod(4);
        let spy = g.put(Seat::P0, "Test Spy");
        g.put(Seat::P1, "Test Isle");
        let walker = g.enter(owner, "Test Walker");
        g.put(owner, "Test Bear");
        let d = g.pass_until(DecisionKind::Attacker);
        g.pick(&d, Opt::attack(spy));
        let aim = g.decide();
        g.pick(&aim, Opt::Defender(Some(walker)));
        let mut d = g.decide();
        while d.kind == DecisionKind::Priority && g.s.turn().step() < TurnStep::DeclareBlockers {
            g.pick(&d, Opt::Pass);
            d = g.decide();
        }
        assert_eq!(d.kind == DecisionKind::Blocker, blockable, "{d:?}");
    }
}

/// CR 508.1c: the ban is asked of each player the creature could attack.
#[test]
fn a_creature_attacks_only_players_who_dont_control() {
    let mut g = pod(4);
    let brawler = g.put(Seat::P0, "Test Brawler");
    g.put(Seat::P2, "Test Isle");
    let d = g.pass_until(DecisionKind::Attacker);
    crate::facade::reference::verify_all_paths(&g.s, &g.t);
    g.pick(&d, Opt::attack(brawler));
    let offered: Vec<_> = g.decide().candidates.options().collect();
    assert_eq!(
        offered,
        [Opt::AttackPlayer(Seat::P1), Opt::AttackPlayer(Seat::P3)]
    );
}

/// Each attacking creature is an occurrence of its own, with the player that creature attacks.
#[test]
fn another_creatures_attack_names_the_player_it_attacks() {
    let mut g = pod(4);
    g.put(Seat::P0, "Test Herald");
    let first = g.put(Seat::P0, "Test Bear");
    let second = g.put(Seat::P0, "Test Bear");
    let third = g.put(Seat::P0, "Test Bear");
    g.attack(&[(first, Seat::P3), (second, Seat::P1), (third, Seat::P3)]);
    // The triggers wait in an order that changes nothing.
    while g.s.turn().number() == 1 && g.s.turn().step() < TurnStep::EndOfCombat {
        let d = g.decide();
        let pass = d.kind == DecisionKind::Priority;
        let first = d.candidates.options().next().unwrap();
        g.pick(&d, if pass { Opt::Pass } else { first });
    }
    // Each Bear also deals 2 combat damage.
    assert_eq!(lost(&g), [0, 3, 0, 6]);
}

/// CR 509.3g's trigger names that player as its effect does, among the permanents too.
#[test]
fn an_unblocked_creatures_trigger_names_the_player_it_attacks() {
    let mut g = pod(4);
    let stinger = g.put(Seat::P0, "Test Stinger");
    let ours = g.put(Seat::P0, "Test Bear");
    let spared = g.put(Seat::P1, "Test Bear");
    g.put(Seat::P2, "Test Bear");
    g.attack(&[(stinger, Seat::P2)]);
    let d = g.pass_until(DecisionKind::Blocker);
    g.pick(&d, Opt::Done);
    // The next question that isn't priority is in a later turn.
    g.pass_until(DecisionKind::Attacker);
    assert_eq!(lost(&g), [0, 0, 1, 0]);
    let left: Vec<_> = (g.s.permanents_with_derived())
        .filter(|(_, d)| d.types.contains(Types::CREATURE))
        .map(|(slot, _)| slot)
        .collect();
    assert_eq!(left, [stinger, ours, spared]);
}

/// The player that a creature attacking alone attacks, not the first defending player.
#[test]
fn a_creature_attacking_alone_names_the_player_it_attacks() {
    let mut g = pod(4);
    let loner = g.put(Seat::P0, "Test Loner");
    g.attack(&[(loner, Seat::P2)]);
    g.pass_until(DecisionKind::Attacker);
    assert_eq!(lost(&g), [0, 0, 1, 0]);
}
