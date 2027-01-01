//! Attackers told apart by their owner, by who else fought and by who chose them, in a game with
//! several players to attack: "can't be blocked unless it's attacking its owner or a permanent its
//! owner controls" (CR 509.1b), "if it was attacking or blocking alone" of a creature that died (CR
//! 506.5), and "only the chosen creatures can attack during that combat phase" (CR 508.1c). The
//! attack picks are checked against the enumerating reference on every path in the last of them.

use super::*;
use crate::facade::reference::verify_all_paths;
use vellum_card::TurnEffect;
use vellum_card::effect::build::{gain_life, sequence, target};
use vellum_card::{
    BlockedBy, Condition, KeywordEffect, Subject, Subtype, Subtypes, TriggerEvent, TurnPhase,
};

/// "This creature can't be blocked unless it's attacking its owner or a permanent its owner
/// controls."
static TURNCOAT: CardDef = vellum_card::card(
    "Test Turncoat",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BlockedBy {
                attackers: Objects::This,
                by: BlockedBy::UnlessAttackingOwner,
            },
            when: When::AsUsual,
        })])
        .power_toughness(2, 2)],
);

/// "Whenever another creature dies, if it was attacking or blocking alone, you gain 1 life."
static MOURNER: CardDef = vellum_card::card(
    "Test Mourner",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            Subject::Another(Filter::Types(Types::CREATURE)),
        ))
        .only_if(&Condition::FoughtAlone(Objects::TriggeredOn))
        .effect(&gain_life(you(), 1))])],
);

/// "{0}: Choose target creature. After this main phase, there is an additional combat phase. Only
/// the chosen creature can attack during that combat phase."
static SUMMONS: Ability = Ability::activated(Cost::NONE)
    .targeting(&ANY_CREATURE)
    .effect(&sequence(&[
        Effect::Turn(TurnEffect::AdditionalPhases {
            after: TurnPhase::Main,
            phases: &[TurnPhase::Combat],
            only: None,
        }),
        Effect::Keyword(&KeywordEffect::CombatOnly(target())),
    ]));
static DUELLISTS: CardDef = vellum_card::card(
    "Test Duellists",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[SUMMONS])],
);

/// A battle that a player other than its controller protects.
static SIEGE: CardDef = vellum_card::card(
    "Test Siege",
    &[Face::EMPTY
        .types(Types::BATTLE)
        .subtypes(Subtypes::of(&[Subtype::Siege]))
        .abilities(&[Ability::siege()])
        .defense(4)],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &BEAR, &WALKER, &TURNCOAT, &MOURNER, &DUELLISTS, &SIEGE,
]);
const DECK: &Decklist = &[
    (20, "Test Land"),
    (6, "Test Bear"),
    (2, "Test Walker"),
    (2, "Test Siege"),
    (2, "Test Turncoat"),
    (1, "Test Mourner"),
    (1, "Test Duellists"),
];

fn game() -> Pod {
    pod_of(&CARDS, DECK, 3, Seat::P0)
}

fn options(d: &Decision<Large>) -> Vec<Opt<Large>> {
    d.candidates.options().collect()
}

/// Who is asked to block P0's creature as it attacks what `defender` puts onto the battlefield, or
/// the player if that is `None`. The creature is P1's own, and every opponent has a creature.
fn asked_to_block(defender: impl Fn(&mut Pod) -> Opt<Large>) -> Option<Seat> {
    let mut g = game();
    let stolen = g.put(Seat::P1, "Test Turncoat");
    g.s.board().set_controller(stolen, Seat::P0);
    for seat in [Seat::P1, Seat::P2] {
        g.put(seat, "Test Bear");
    }
    let aim_at = defender(&mut g);
    // Its controller changed this turn, so it attacks on P0's next.
    let d = g.pass_until(DecisionKind::Attacker);
    let d = if g.s.turn().number() == 1 && !options(&d).contains(&Opt::attack(stolen)) {
        g.pick(&d, Opt::Done);
        g.pass_until(DecisionKind::Attacker)
    } else {
        d
    };
    g.pick(&d, Opt::attack(stolen));
    let aim = g.decide();
    g.pick(&aim, aim_at);
    let mut d = g.decide();
    while d.kind == DecisionKind::Priority && g.s.turn().step() < TurnStep::DeclareBlockers {
        g.pick(&d, Opt::Pass);
        d = g.decide();
    }
    (d.kind == DecisionKind::Blocker).then_some(d.player)
}

#[test]
fn a_stolen_creature_can_be_blocked_only_while_it_attacks_its_owner() {
    assert_eq!(
        asked_to_block(|_| Opt::AttackPlayer(Seat::P1)),
        Some(Seat::P1)
    );
    assert_eq!(asked_to_block(|_| Opt::AttackPlayer(Seat::P2)), None);
}

#[test]
fn its_owners_planeswalker_counts_as_its_owner_does() {
    for (controller, asked) in [(Seat::P1, Some(Seat::P1)), (Seat::P2, None)] {
        let at_walker = |g: &mut Pod| Opt::Defender(Some(g.enter(controller, "Test Walker")));
        assert_eq!(asked_to_block(at_walker), asked);
    }
}

/// A battle's protector defends it, and its controller is who the creature's owner must be.
#[test]
fn a_battle_counts_for_its_controller_and_is_blocked_for_by_its_protector() {
    for (controller, protector, asked) in [
        (Seat::P1, Seat::P2, Some(Seat::P2)),
        (Seat::P2, Seat::P1, None),
    ] {
        let at_battle = |g: &mut Pod| {
            let battle = g.enter(controller, "Test Siege");
            g.s.set_protector(battle, protector).unwrap();
            Opt::Defender(Some(battle))
        };
        assert_eq!(asked_to_block(at_battle), asked);
    }
}

/// How much life P0, who controls the Mourner, gains from a combat in which `attackers` of P0's
/// creatures attack P1 and then P2 in turn, and each player in `blockers` blocks with one.
fn mourned(attackers: usize, blockers: &[Seat]) -> i64 {
    let mut g = game();
    g.put(Seat::P0, "Test Mourner");
    let at = [Seat::P1, Seat::P2];
    let attacks: Vec<_> = (0..attackers)
        .map(|i| (g.put(Seat::P0, "Test Bear"), at[i]))
        .collect();
    let blocks: Vec<_> = (blockers.iter())
        .map(|&seat| (seat, g.put(seat, "Test Bear")))
        .collect();
    g.attack(&attacks);
    for (seat, bear) in blocks {
        let d = g.pass_until(DecisionKind::Blocker);
        assert_eq!(d.player, seat);
        g.pick(&d, Opt::Block(bear));
    }
    while g.s.turn().number() == 1 && g.s.turn().step() < TurnStep::End {
        let d = g.decide();
        let pass = d.kind == DecisionKind::Priority;
        // Triggers that wait together are in an order that changes nothing.
        let first = options(&d)[0];
        g.pick(&d, if pass { Opt::Pass } else { first });
    }
    g.s.player(Seat::P0).life().to_i64() - 20
}

/// Two Bears that kill each other each fought alone, though they die together.
#[test]
fn a_lone_attacker_and_a_lone_blocker_that_die_together_each_fought_alone() {
    assert_eq!(mourned(1, &[Seat::P1]), 2);
}

/// Of two attackers neither is alone, whomever each attacks, and the one creature that blocked is.
#[test]
fn a_lone_blocker_of_two_attackers_is_the_only_one_that_fought_alone() {
    assert_eq!(mourned(2, &[Seat::P1]), 1);
}

/// A creature blocking for another player keeps a blocker from being alone.
#[test]
fn blockers_of_two_defending_players_are_not_alone() {
    assert_eq!(mourned(2, &[Seat::P1, Seat::P2]), 0);
}

/// A game in which P0 has chosen one of three Bears for each of two added combats. The combat added
/// last is played first.
fn two_summons() -> (Pod, [Slot; 3]) {
    let mut g = game();
    let source = g.put(Seat::P0, "Test Duellists");
    let bears = std::array::from_fn(|_| g.put(Seat::P0, "Test Bear"));
    g.resolve(source, &SUMMONS, Some(bears[1]));
    g.resolve(source, &SUMMONS, Some(bears[0]));
    (g, bears)
}

/// The attackers P0 is offered, after the reference has checked every declaration.
fn attackers(g: &mut Pod) -> Decision<Large> {
    let d = g.pass_until(DecisionKind::Attacker);
    verify_all_paths(&g.s, &g.t);
    d
}

#[test]
fn each_added_combat_has_its_own_chosen_creature_and_the_turns_own_has_none() {
    let (mut g, bears) = two_summons();
    for chosen in [bears[0], bears[1]] {
        let d = attackers(&mut g);
        assert_eq!(options(&d), [Opt::Done, Opt::attack(chosen)]);
        g.pick(&d, Opt::Done);
    }
    let d = attackers(&mut g);
    let [first, second, third] = bears.map(Opt::attack);
    assert_eq!(options(&d), [Opt::Done, first, second, third]);
    assert_eq!(g.s.turn().number(), 1);
}

/// CR 400.7: a chosen creature that left and came back is another object, so nothing can attack in
/// its combat.
#[test]
fn a_chosen_creature_that_returned_is_not_the_one_chosen() {
    let (mut g, bears) = two_summons();
    g.s.board().place(bears[0], Zone::Exile).unwrap();
    g.s.board().place(bears[0], Zone::Battlefield).unwrap();
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    let d = attackers(&mut g);
    assert_eq!(options(&d), [Opt::Done, Opt::attack(bears[1])]);
}
