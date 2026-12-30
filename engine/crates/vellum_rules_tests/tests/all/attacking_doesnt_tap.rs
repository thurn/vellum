//! "You may have this creature gain "this creature can't attack" until end of combat. If you do,
//! attacking doesn't cause creatures you control to tap this combat if it is untapped.": which
//! attackers tap is read as they are declared (see CR 508.1f), and it isn't vigilance.

use vellum_card::effect::build::{change_rule, if_then, if_you_do, may, sequence, you};
use vellum_card::{Duration, Governed, Keywords, Players, RuleChange, Trigger, When};

use super::chosen_hand_size::Table;
use crate::LAND;
use crate::facade::card::{Ability, CardDef, Face, Objects, Types};
use crate::facade::filter::Filter;
use crate::facade::ids::Seat;
use crate::facade::state::{TurnStep, Zone};
use crate::facade::{CardTable, DecisionKind, Decklist, Large, Opt};

type Slot = <Large as crate::facade::Layout>::Slot;

static STAYS_HOME: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Attack(Objects::This),
    when: When::Never,
};
static NO_TAPPING: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::AttackingDoesntTap {
        creatures: Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        },
        while_untapped: Objects::This,
    },
    when: When::AsUsual,
};
static CAPTAIN: CardDef = vellum_card::card(
    "Test Captain",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
                &sequence(&[
                    may(you(), &change_rule(&STAYS_HOME, Duration::EndOfCombat)),
                    if_then(
                        if_you_do(),
                        &change_rule(&NO_TAPPING, Duration::EndOfCombat),
                    ),
                ]),
            ),
        ])
        .power_toughness(5, 4)],
);
static BEAR: CardDef = vellum_card::card(
    "Test Bear",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(2, 2)],
);
static WATCHER: CardDef = vellum_card::card(
    "Test Watcher",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .keywords(Keywords::VIGILANCE)
        .power_toughness(2, 2)],
);

static CARDS: CardTable = CardTable::new(&[&CAPTAIN, &BEAR, &WATCHER, &LAND]);
const DECK: &Decklist = &[
    (4, "Test Captain"),
    (8, "Test Bear"),
    (4, "Test Watcher"),
    (24, "Test Land"),
];

/// Answers the captain's question at the beginning of combat.
fn answer(g: &mut Table, yes: bool) {
    let d = g.pass_until(DecisionKind::YesNo);
    assert_eq!(d.player, Seat::P0);
    g.pick(&d, if yes { Opt::Yes } else { Opt::No });
}

/// Declares each creature attacking the player beside it.
fn attack(g: &mut Table, attacks: &[(Slot, Seat)]) {
    for &(creature, player) in attacks {
        let d = g.pass_until(DecisionKind::Attacker);
        g.pick(&d, Opt::attack(creature));
        let aim = g.decide();
        assert_eq!(aim.kind, DecisionKind::AttackTarget);
        g.pick(&aim, Opt::AttackPlayer(player));
    }
    let d = g.decide();
    if d.kind == DecisionKind::Attacker {
        g.pick(&d, Opt::Done);
    }
}

fn tapped(g: &Table, slot: Slot) -> bool {
    g.s.object(slot).is_tapped()
}

/// A game of three players with a captain and a bear of P0's.
fn game() -> (Table, Slot, Slot) {
    let mut g = Table::new(&CARDS, DECK, 3);
    let captain = g.put(Seat::P0, "Test Captain");
    let bear = g.put(Seat::P0, "Test Bear");
    (g, captain, bear)
}

#[test]
fn after_a_yes_attackers_at_each_player_stay_untapped_and_after_a_no_they_tap() {
    for yes in [true, false] {
        let (mut g, _, bear) = game();
        let other = g.put(Seat::P0, "Test Bear");
        answer(&mut g, yes);
        attack(&mut g, &[(bear, Seat::P1), (other, Seat::P2)]);
        assert_eq!([tapped(&g, bear), tapped(&g, other)], [!yes, !yes]);
    }
}

#[test]
fn creatures_tap_once_the_captain_is_tapped_or_gone() {
    for gone in [true, false] {
        let (mut g, captain, bear) = game();
        answer(&mut g, true);
        // The trigger has resolved; the declaration is still to come.
        g.pass_until(DecisionKind::Attacker);
        if gone {
            g.put_into_graveyard(captain);
        } else {
            g.s.board().set_tapped(captain, true);
            g.rederive();
        }
        attack(&mut g, &[(bear, Seat::P1)]);
        assert!(tapped(&g, bear), "gone: {gone}");
    }
}

#[test]
fn a_creature_gained_after_the_effect_began_stays_untapped_and_vigilance_is_not_given() {
    let (mut g, _, bear) = game();
    let watcher = g.put(Seat::P0, "Test Watcher");
    answer(&mut g, true);
    g.pass_until(DecisionKind::Attacker);
    let late = g.put(Seat::P0, "Test Bear");
    attack(
        &mut g,
        &[(bear, Seat::P1), (watcher, Seat::P1), (late, Seat::P1)],
    );
    assert!([bear, watcher, late].iter().all(|&slot| !tapped(&g, slot)));
    assert!(!g.s.derived(bear).keywords.contains(Keywords::VIGILANCE));
}
