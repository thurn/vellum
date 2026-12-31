//! "You may have defending player play with their hand revealed for as long as this creature remains
//! on the battlefield": a resolving effect starts [`PlayerRules::HAND_REVEALED`] (CR 701.20a) for the
//! player its creature attacked (CR 508.5), and that player alone keeps it until the creature
//! leaves (CR 611.2b).

use super::*;
use crate::facade::replacement::event::Sink;
use crate::facade::zone::Place;
use vellum_card::effect::build::may;
use vellum_card::{PlayerRules, SourceBound};

static HAND_SHOWN: RuleChange = RuleChange {
    players: Players::DefendingPlayer,
    what: Governed::Player(PlayerRules::HAND_REVEALED),
    when: When::AsUsual,
};
static INFORMER: CardDef = vellum_card::card(
    "Test Informer",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .abilities(&[
            Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED).effect(&may(
                you(),
                &change_rule(&HAND_SHOWN, Duration::WhileSource(SourceBound::REMAINS)),
            )),
        ])
        .power_toughness(0, 4)],
);
static SPIES: CardTable = CardTable::new(&[&LAND, &INFORMER]);
const DECK: &Decklist = &[(56, "Test Land"), (4, "Test Informer")];

/// Puts a card of `player`'s library into their hand, where nobody else has seen it.
fn deal(g: &mut Pod, player: Seat) -> Slot {
    let library = g.s.zone(ZoneKey::Of(player, Zone::Library));
    let slot = crate::fixture_slots(library).next().unwrap();
    g.s.board().place(slot, Zone::Hand).unwrap();
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    for viewer in g.s.players().in_seat_order() {
        if viewer != player {
            g.s.forget(viewer, slot);
        }
    }
    slot
}

/// An Informer of P0's attacks P2 of four players and isn't blocked. Its ability has resolved, with
/// `answer` to its question.
fn attacked_p2(answer: Opt<Large>) -> (Pod, Slot) {
    let mut g = pod_of(&SPIES, DECK, 4, Seat::P0);
    let informer = g.put(Seat::P0, "Test Informer");
    g.attack(&[(informer, Seat::P2)]);
    let d = g.pass_until(DecisionKind::YesNo);
    g.pick(&d, answer);
    g.decide();
    (g, informer)
}

/// Which players' hands P0 sees, by a card dealt now to each of P1, P2 and P3.
fn seen(g: &mut Pod) -> [bool; 3] {
    let dealt = [Seat::P1, Seat::P2, Seat::P3].map(|player| deal(g, player));
    g.decide();
    dealt.map(|slot| g.s.knows(Seat::P0, slot))
}

#[test]
fn only_the_player_attacked_shows_their_hand() {
    let (mut g, _) = attacked_p2(Opt::Yes);
    assert_eq!(seen(&mut g), [false, true, false]);
    // It lasts beyond the turn, and beyond the attack that named the player.
    while g.s.turn().number() == 1 {
        let d = g.pass_until(DecisionKind::Priority);
        g.pick(&d, Opt::Pass);
        g.decide();
    }
    assert_eq!(seen(&mut g), [false, true, false]);
}

#[test]
fn a_hand_left_hidden_stays_hidden() {
    let (mut g, _) = attacked_p2(Opt::No);
    assert_eq!(seen(&mut g), [false; 3]);
}

/// The hand is hidden from then on once the creature has left, also if it comes back, since it is
/// a new object then (see CR 400.7).
#[test]
fn it_ends_as_the_creature_leaves_the_battlefield() {
    let (mut g, informer) = attacked_p2(Opt::Yes);
    for zone in [Zone::Graveyard, Zone::Battlefield] {
        g.s.move_object(&mut Sink::off(), informer, zone, Place::Top)
            .unwrap();
        crate::facade::rederive(&mut g.s, &g.t).unwrap();
        assert_eq!(seen(&mut g), [false; 3]);
    }
}

/// CR 611.2b: the duration never begins if the creature left while its ability was on the stack.
#[test]
fn nothing_is_shown_if_the_creature_left_first() {
    let mut g = pod_of(&SPIES, DECK, 4, Seat::P0);
    let informer = g.put(Seat::P0, "Test Informer");
    g.attack(&[(informer, Seat::P2)]);
    while g.s.stack().is_empty() {
        let d = g.decide();
        if g.s.stack().is_empty() {
            g.pick(&d, Opt::Pass);
        }
    }
    g.s.move_object(&mut Sink::off(), informer, Zone::Graveyard, Place::Top)
        .unwrap();
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    let mut d = g.decide();
    while !g.s.stack().is_empty() {
        let answer = if d.kind == DecisionKind::YesNo {
            Opt::Yes
        } else {
            Opt::Pass
        };
        g.pick(&d, answer);
        d = g.decide();
    }
    assert_eq!(seen(&mut g), [false; 3]);
}
