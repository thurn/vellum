//! An Aura that enchants a player, attacks on and by that player, and creatures enchanted by the
//! reader's Auras, in a game with several players.

use super::*;
use vellum_card::effect::build::{
    attach_to_player, gain_life, lose_life, may, reattach_each_to_chosen_opponent, this, you,
};
use vellum_card::{Declared, ObjectAbility, Subtype, Subtypes, Trigger};

const AURA: Face = Face::EMPTY
    .types(Types::ENCHANTMENT)
    .subtypes(Subtypes::of(&[Subtype::Aura]));

static ATTACKED: Trigger = Trigger::attack_with(
    Players::You,
    Filter::Any,
    Declared::ANY.at_enchanted_player(),
);
static ATTACKS_YOU: Trigger =
    Trigger::attack_with(Players::EachPlayer, Filter::Any, Declared::ANY.at_you());

/// "Enchant opponent", "whenever you attack enchanted player, that player loses 2 life" and
/// "whenever a player attacks you, you may attach this Aura to that player".
pub(super) static NEMESIS: CardDef = vellum_card::card(
    "Test Nemesis",
    &[AURA.abilities(&[
        Ability::spell().target(&TargetSpec::opponent()),
        Ability::triggered(&ATTACKED).effect(&lose_life(Players::ThatPlayer, 2)),
        Ability::triggered(&ATTACKS_YOU)
            .effect(&may(you(), &attach_to_player(this(), Players::ThatPlayer))),
    ])],
);

static ENCHANTED_ATTACK: Trigger = Trigger::attack_with(
    Players::EachPlayer,
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::EnchantedByYou]),
    Declared::ANY,
);

/// "Whenever one or more creatures that are enchanted by an Aura you control attack, you gain
/// 1 life."
pub(super) static MENTOR: CardDef = vellum_card::card(
    "Test Mentor",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::triggered(&ENCHANTED_ATTACK).effect(&gain_life(you(), 1))])],
);

/// "Enchant creature."
pub(super) static BOND: CardDef = vellum_card::card(
    "Test Bond",
    &[AURA.abilities(&[Ability::spell().target(&TargetSpec::creature())])],
);

/// Puts the Nemesis of `owner`'s onto the battlefield attached to `player`.
fn nemesis(g: &mut Pod, owner: Seat, player: Seat) -> Slot {
    let aura = g.put(owner, "Test Nemesis");
    let permanent = g.s.permanent_at(aura).unwrap();
    g.s.attach_to_player(permanent, player);
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    aura
}

/// Passes and answers each "may" with `accept` until combat damage, and returns how many times a
/// player was asked. A step where nobody can act asks nothing, so the next declaration of
/// attackers ends it too.
fn settle(g: &mut Pod, accept: bool) -> usize {
    let mut asked = 0;
    loop {
        let d = g.decide();
        if d.candidates.options().any(|o| o == Opt::Yes) {
            asked += 1;
            g.pick(&d, if accept { Opt::Yes } else { Opt::No });
        } else if d.kind == DecisionKind::Attacker || g.s.turn().step() >= TurnStep::CombatDamage {
            return asked;
        } else if d.kind == DecisionKind::Blocker {
            g.pick(&d, Opt::Done);
        } else {
            g.pick(&d, Opt::Pass);
        }
    }
}

fn life(g: &Pod) -> [i64; 4] {
    std::array::from_fn(|i| g.s.player(Seat::ALL[i]).life().to_i64())
}

/// CR 508.3e: only an attack on the enchanted player counts, and it counts once.
#[test]
fn only_an_attack_on_the_enchanted_player_triggers() {
    for (attacked, lost) in [(&[Seat::P2, Seat::P3][..], 0), (&[Seat::P1, Seat::P2], 2)] {
        let mut g = pod(4);
        nemesis(&mut g, Seat::P0, Seat::P1);
        let bears = [g.put(Seat::P0, "Test Bear"), g.put(Seat::P0, "Test Bear")];
        g.attack(&[(bears[0], attacked[0]), (bears[1], attacked[1])]);
        settle(&mut g, false);
        assert_eq!(life(&g)[1], 20 - lost - if lost > 0 { 2 } else { 0 });
    }
}

/// The Aura moves to a player who attacks its controller, if they accept, and nothing is asked
/// when the attacker is the player it is already on.
#[test]
fn the_aura_moves_to_a_player_who_attacks_its_controller() {
    for (attacker, accept, asked, host) in [
        (Seat::P2, true, 1, Seat::P2),
        (Seat::P2, false, 1, Seat::P1),
        (Seat::P1, true, 0, Seat::P1),
    ] {
        let mut g = pod_from(4, attacker);
        let aura = nemesis(&mut g, Seat::P0, Seat::P1);
        let bear = g.put(attacker, "Test Bear");
        g.attack(&[(bear, Seat::P0)]);
        assert_eq!(settle(&mut g, accept), asked, "{attacker:?}");
        assert_eq!(g.s.object(aura).enchanted_player(), Some(host));
    }
}

/// CR 303.4e: the Aura's controller and the creature's may differ. It is the Aura's controller
/// who counts, once however many of those creatures attack.
#[test]
fn creatures_enchanted_by_your_auras_count_whoever_controls_them() {
    for (aura_owner, gained) in [(Seat::P0, 1), (Seat::P1, 0)] {
        let mut g = pod_from(3, Seat::P1);
        g.put(Seat::P0, "Test Mentor");
        let bears = [g.put(Seat::P1, "Test Bear"), g.put(Seat::P1, "Test Bear")];
        for bear in bears {
            let bond = g.put(aura_owner, "Test Bond");
            let (bond, bear) = (g.s.permanent_at(bond), g.s.permanent_at(bear));
            g.s.attach(bond.unwrap(), bear.unwrap());
        }
        crate::facade::rederive(&mut g.s, &g.t).unwrap();
        g.attack(&[(bears[0], Seat::P2), (bears[1], Seat::P2)]);
        settle(&mut g, false);
        assert_eq!(life(&g)[0], 20 + gained, "{aura_owner:?}");
    }
}

/// "{0}: For each Aura attached to you, attach it to an opponent of your choice."
static PASS_ON: Ability = Ability::activated(Cost::NONE).effect(&reattach_each_to_chosen_opponent(
    permanents(Filter::All(&[
        Filter::Subtype(Subtype::Aura),
        Filter::AttachedToPlayer(&Players::You),
    ])),
));

pub(super) static SCAPEGOAT: CardDef = vellum_card::card(
    "Test Scapegoat",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[PASS_ON])],
);

const PASSING: &Decklist = &[
    (20, "Test Land"),
    (4, "Test Nemesis"),
    (4, "Test Scapegoat"),
];

/// P0 activates the Scapegoat and it resolves. Answers each choice of a player with the next of
/// `chosen`, and returns the players each of them was made among.
fn pass_on(g: &mut Pod, chosen: &[Seat]) -> Vec<Vec<Seat>> {
    let scapegoat = g.put(Seat::P0, "Test Scapegoat");
    let d = g.decide();
    g.pick(
        &d,
        Opt::Activate {
            slot: scapegoat,
            ability: ObjectAbility::own(0),
        },
    );
    let mut offers = Vec::new();
    loop {
        let d = g.decide();
        if d.kind == DecisionKind::Priority {
            if g.s.stack().is_empty() {
                assert_eq!(offers.len(), chosen.len());
                return offers;
            }
            g.pick(&d, Opt::Pass);
            continue;
        }
        assert_eq!(d.player, Seat::P0, "the controller chooses");
        let players = d.candidates.options().map(|o| match o {
            Opt::Player(player) => player,
            other => panic!("{other:?} offered"),
        });
        let players: Vec<Seat> = players.collect();
        g.pick(&d, Opt::Player(chosen[offers.len()]));
        offers.push(players);
    }
}

/// Each Aura attached to you goes to a player chosen for it alone, among the opponents it can
/// enchant (see CR 303.4c): one with "enchant opponent" can't go to its own controller. An Aura on
/// another player stays.
#[test]
fn each_aura_on_you_goes_to_an_opponent_it_can_enchant() {
    let mut g = pod_with(PASSING, 4, Seat::P0);
    let of_p1 = nemesis(&mut g, Seat::P1, Seat::P0);
    let of_p2 = nemesis(&mut g, Seat::P2, Seat::P0);
    let elsewhere = nemesis(&mut g, Seat::P0, Seat::P3);
    let offers = pass_on(&mut g, &[Seat::P3, Seat::P1]);
    assert_eq!(offers, [[Seat::P2, Seat::P3], [Seat::P1, Seat::P3]]);
    for (aura, host) in [(of_p1, Seat::P3), (of_p2, Seat::P1), (elsewhere, Seat::P3)] {
        assert_eq!(g.s.object(aura).enchanted_player(), Some(host));
    }
}

/// With one opponent the Aura can enchant nothing is asked, and with none it stays where it is
/// (see CR 701.3b).
#[test]
fn an_aura_with_one_place_to_go_or_none_asks_nothing() {
    for (seats, host) in [(3, Seat::P2), (2, Seat::P0)] {
        let mut g = pod_with(PASSING, seats, Seat::P0);
        let aura = nemesis(&mut g, Seat::P1, Seat::P0);
        assert!(pass_on(&mut g, &[]).is_empty());
        assert_eq!(g.s.object(aura).enchanted_player(), Some(host), "{seats}");
    }
}
