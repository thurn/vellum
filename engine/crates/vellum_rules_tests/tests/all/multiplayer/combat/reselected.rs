//! What an attacking creature attacks reselected while it attacks (CR 508.7), creatures goaded
//! by a static ability (CR 701.15b), and the combat phase ended early (CR 725.2).

use super::*;
use crate::facade::reference::verify_all_paths;
use vellum_card::{CombatEffect, KeywordEffect, ObjectAbility};

/// "{0}: You may reselect which player or permanent target attacking creature is attacking." and
/// "{0}: End the combat phase."
pub(super) static TACTICIAN: CardDef = vellum_card::card(
    "Test Tactician",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[
        Ability::activated(Cost::NONE)
            .target(&TargetSpec::permanent(Filter::Attacking))
            .effect(&Effect::Keyword(&KeywordEffect::Combat(
                CombatEffect::ReselectAttackTarget {
                    attackers: Objects::Target(SpecIx::new(0)),
                    optional: true,
                },
            ))),
        Ability::activated(Cost::NONE).effect(&Effect::Keyword(&KeywordEffect::Combat(
            CombatEffect::EndCombatPhase,
        ))),
    ])],
);

/// "All creatures are goaded." and "{0}: Tap each goaded creature."
pub(super) static HUNTER: CardDef = vellum_card::card(
    "Test Hunter",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::GoadedMatching(permanents(Filter::Types(Types::CREATURE))),
            when: When::AsUsual,
        }),
        Ability::activated(Cost::NONE).effect(&Effect::Tap(permanents(Filter::Goaded))),
    ])],
);

const DECK: &Decklist = &[
    (30, "Test Land"),
    (2, "Test Bear"),
    (1, "Test Raider"),
    (1, "Test Walker"),
    (1, "Test Tactician"),
    (1, "Test Hunter"),
];

/// A game of three seats that play [`DECK`], at P0's first precombat main phase.
fn game() -> Pod {
    pod_with(DECK, 3, Seat::P0)
}

impl Pod {
    /// The player with priority activates ability `ability` of `source`, choosing `target` if it
    /// has one, and everyone passes until something other than priority is asked or it is done.
    pub(super) fn activate(&mut self, source: Slot, ability: u8, target: Option<Slot>) {
        let d = self.decide();
        let opt = (d.candidates.options())
            .find(|o| {
                matches!(o, Opt::Activate { slot, ability: at }
                    if *slot == source && *at == ObjectAbility::own(ability))
            })
            .unwrap_or_else(|| panic!("no ability {ability} in {d:?}"));
        self.pick(&d, opt);
        if let Some(target) = target {
            let d = self.decide();
            if d.kind != DecisionKind::Priority {
                let i = (0..d.len() as u16)
                    .find(|&i| d.candidates.object(Choice(i)) == Some(target))
                    .unwrap_or_else(|| panic!("no target {target:?} in {d:?}"));
                apply(&mut self.s, &self.t, &mut self.x, &mut Replay, Choice(i));
            }
        }
        loop {
            // The others may pass unasked, so the stack may be empty by the time P0 is asked.
            let d = self.decide();
            if d.kind != DecisionKind::Priority || self.s.stack().is_empty() {
                return;
            }
            self.pick(&d, Opt::Pass);
        }
    }
}

/// CR 508.7a, 508.7c: the player the creature attacks changes to any opponent or planeswalker of
/// its controller's, the creature stays an attacker, and its attack trigger does not trigger
/// again. "Test Raider" makes the defending player lose 1 life as it attacks.
#[test]
fn a_reselected_creature_attacks_another_player_without_attacking_again() {
    let mut g = game();
    let raider = g.put(Seat::P0, "Test Raider");
    let tactician = g.put(Seat::P0, "Test Tactician");
    let walker = g.enter(Seat::P2, "Test Walker");
    g.attack(&[(raider, Seat::P1)]);
    while !g.s.stack().is_empty() {
        let d = g.decide();
        g.pick(&d, Opt::Pass);
    }
    let life = |g: &Pod| [1, 2].map(|i| g.s.player(Seat::ALL[i]).life().to_i64());
    let after_trigger = life(&g);

    g.activate(tactician, 0, Some(raider));
    let aim = g.decide();
    assert_eq!(
        (aim.kind, aim.player),
        (DecisionKind::AttackTarget, Seat::P0)
    );
    let offered: Vec<_> = aim.candidates.options().collect();
    assert_eq!(
        offered,
        [
            Opt::AttackPlayer(Seat::P1),
            Opt::AttackPlayer(Seat::P2),
            Opt::Defender(Some(walker)),
        ],
        "never its own controller"
    );
    g.pick(&aim, Opt::AttackPlayer(Seat::P2));
    let _ = g.decide();
    assert!(g.s.object(raider).is_attacking());
    assert_eq!(g.s.defending_player(raider), Some(Seat::P2));
    assert!(g.s.stack().is_empty(), "nothing triggers");
    assert_eq!(life(&g), after_trigger);
}

/// CR 508.7b: a goaded creature may be made to attack the player who goaded it.
#[test]
fn reselecting_ignores_what_the_declaration_required() {
    let mut g = game();
    let bear = g.put(Seat::P0, "Test Bear");
    let tactician = g.put(Seat::P0, "Test Tactician");
    g.put(Seat::P1, "Test Hunter");
    let _ = g.pass_until(DecisionKind::Priority);
    while !g.s.object(bear).is_attacking() {
        let d = g.decide();
        let pass = d.kind == DecisionKind::Priority;
        assert!(pass, "it attacks P2, the one legal declaration: {d:?}");
        g.pick(&d, Opt::Pass);
        let _ = g.decide();
    }
    assert_eq!(g.s.defending_player(bear), Some(Seat::P2));
    g.activate(tactician, 0, Some(bear));
    let aim = g.decide();
    g.pick(&aim, Opt::AttackPlayer(Seat::P1));
    let _ = g.decide();
    assert_eq!(g.s.defending_player(bear), Some(Seat::P1));
}

/// CR 701.15b, 701.15c: each permanent that says so goads for its own controller, for as long as
/// it is on the battlefield, and `Filter::Goaded` accepts what it goads.
#[test]
fn a_static_ability_goads_for_its_controller_while_it_lasts() {
    let mut g = game();
    let bear = g.put(Seat::P0, "Test Bear");
    let only = |players: &[Seat]| {
        (players.iter()).fold(vellum_kernel::PlayerSet::default(), |mut set, &p| {
            set.insert(p);
            set
        })
    };
    assert!(g.s.goaders_of(&g.t, bear).is_empty());
    let hunter = g.put(Seat::P1, "Test Hunter");
    assert_eq!(g.s.goaders_of(&g.t, bear), only(&[Seat::P1]));
    let own = g.put(Seat::P0, "Test Hunter");
    assert_eq!(g.s.goaders_of(&g.t, bear), only(&[Seat::P0, Seat::P1]));
    g.s.board().place(hunter, Zone::Graveyard).unwrap();
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    assert_eq!(g.s.goaders_of(&g.t, bear), only(&[Seat::P0]));

    g.activate(own, 1, None);
    assert!(g.s.object(bear).is_tapped(), "a goaded creature");
}

/// CR 701.15b: creatures a static ability goads must all attack, and a player other than the one
/// who controls it. The picks reach what the reference declares.
#[test]
fn creatures_goaded_by_a_static_ability_attack_somebody_else() {
    let mut g = game();
    let bear = g.put(Seat::P0, "Test Bear");
    g.put(Seat::P0, "Test Raider");
    g.put(Seat::P1, "Test Hunter");
    let d = g.pass_until(DecisionKind::Attacker);
    verify_all_paths(&g.s, &g.t);
    assert!(!d.candidates.options().any(|o| o == Opt::Done), "{d:?}");
    g.pick(&d, Opt::attack(bear));
    let _ = g.decide();
    assert_eq!(g.s.defending_player(bear), Some(Seat::P2));
}

/// CR 725.2d, 725.2e: combat ends with no damage and no end of combat step, and the active player
/// gets priority in the postcombat main phase, with the attack trigger that waited exiled.
#[test]
fn ending_the_combat_phase_goes_straight_to_the_next_phase() {
    let mut g = game();
    let raider = g.put(Seat::P0, "Test Raider");
    let bear = g.put(Seat::P0, "Test Bear");
    let tactician = g.put(Seat::P0, "Test Tactician");
    g.attack(&[(raider, Seat::P1), (bear, Seat::P2)]);
    assert_eq!(g.s.stack().len(), 1, "the attack trigger waits below");
    let lives = |g: &Pod| [0, 1, 2].map(|i| g.s.player(Seat::ALL[i]).life().to_i64());
    let before = lives(&g);
    g.activate(tactician, 1, None);
    let d = g.decide();
    assert_eq!((d.kind, d.player), (DecisionKind::Priority, Seat::P0));
    assert_eq!(g.s.turn().step(), TurnStep::PostcombatMain);
    assert!(g.s.stack().is_empty());
    assert!(!g.s.object(bear).is_attacking() && !g.s.object(raider).is_attacking());
    assert_eq!(lives(&g), before);
    assert_eq!(g.s.turn().active(), Seat::P0);
}

/// CR 725.2g: outside a combat phase, nothing happens.
#[test]
fn ending_the_combat_phase_does_nothing_in_a_main_phase() {
    let mut g = game();
    let tactician = g.put(Seat::P0, "Test Tactician");
    g.activate(tactician, 1, None);
    let d = g.decide();
    assert_eq!(d.kind, DecisionKind::Priority);
    assert_eq!(g.s.turn().step(), TurnStep::PrecombatMain);
}

/// CR 725.2: the beginning of combat step is part of the phase, so ending the phase then leaves no
/// attack to declare.
#[test]
fn ending_the_combat_phase_before_attackers_skips_the_declaration() {
    let mut g = game();
    g.put(Seat::P0, "Test Bear");
    let tactician = g.put(Seat::P0, "Test Tactician");
    while g.s.turn().step() != TurnStep::BeginningOfCombat {
        let d = g.decide();
        g.pick(&d, Opt::Pass);
        let _ = g.decide();
    }
    g.activate(tactician, 1, None);
    let d = g.decide();
    assert_eq!((d.kind, d.player), (DecisionKind::Priority, Seat::P0));
    assert_eq!(g.s.turn().step(), TurnStep::PostcombatMain);
}
