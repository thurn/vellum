//! "Gain control of target creature for as long as that player is the monarch"
//! (`Duration::WhileMonarch`, CR 611.2b), as the crown moves and as the monarch leaves (CR 726.4).

use vellum_card::designations::THE_MONARCH;
use vellum_card::effect::build::{become_monarch, target_player};
use vellum_card::{Governed, PlayerRules, RuleChange, When};

use super::*;

/// The shape of Garland, Royal Kidnapper, for the table to read what a game with it needs. It stays in
/// its library.
static KIDNAPPER: CardDef = vellum_card::card(
    "Test Kidnapper",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[
            Ability::triggered(&Trigger::ENTERS)
                .target(&TargetSpec::opponent())
                .effect(&become_monarch(target_player())),
            Ability::triggered(&Trigger::takes(
                PlayerDesignation::Monarch,
                Players::EachOpponent,
            ))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::WhileMonarch(&Players::ThatPlayer),
            )),
        ],
        ..Face::EMPTY
    }],
)
.creating(&[&THE_MONARCH]);

/// "You can't become the monarch."
static UNCROWNED: CardDef = vellum_card::card(
    "Test Uncrowned",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::CANT_BECOME_MONARCH),
            when: When::AsUsual,
        })],
        ..Face::EMPTY
    }],
);

static CROWN_CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &SLIDE, &KIDNAPPER, &UNCROWNED]);

const CROWN_DECK: &Decklist = &[
    (30, "Test Land"),
    (8, "Test Bear"),
    (1, "Test Slide"),
    (1, "Test Kidnapper"),
    (1, "Test Uncrowned"),
];

/// It names the target's controller, where a card names the player its ability triggered on.
static WHILE_CROWNED: Ability = Ability::activated(vellum_card::Cost::NONE)
    .targeting(&[TargetSpec::creature()])
    .effect(&modify(
        target(),
        &[Modification::Control],
        Duration::WhileMonarch(&Players::ControllerOf(target())),
    ));

impl Pod {
    /// `player` becomes the monarch in the middle of a resolution.
    fn crown(&mut self, player: Seat) {
        let _ = self.s.take_designation(player, PlayerDesignation::Monarch);
        self.refresh();
    }
}

/// P0's thief and P1's creature in a game of three.
fn kidnapping() -> (Pod, Slot, Slot) {
    let mut g = pod_of(3, &CROWN_CARDS, CROWN_DECK);
    g.hold();
    let thief = g.put(Seat::P0, "Test Bear");
    let bear = g.put(Seat::P1, "Test Bear");
    (g, thief, bear)
}

#[test]
fn control_ends_as_the_crown_moves_and_does_not_come_back_with_it() {
    let (mut g, thief, bear) = kidnapping();
    // With no monarch, and with another one, it never begins.
    g.resolve(thief, &WHILE_CROWNED, bear);
    assert_eq!(g.s.controller(bear), Seat::P1);
    g.crown(Seat::P2);
    g.resolve(thief, &WHILE_CROWNED, bear);
    assert_eq!(g.s.controller(bear), Seat::P1);

    g.crown(Seat::P1);
    g.resolve(thief, &WHILE_CROWNED, bear);
    assert_eq!(g.s.controller(bear), Seat::P0);
    // P1 becomes the monarch again without having ceased to be: nothing ends.
    g.crown(Seat::P1);
    assert_eq!(g.s.controller(bear), Seat::P0);
    // It ends at once, with no state-based check between.
    g.crown(Seat::P2);
    assert_eq!(g.s.controller(bear), Seat::P1);
    g.crown(Seat::P1);
    assert_eq!(g.s.controller(bear), Seat::P1, "it ended for good");
    g.s.check_invariants(&g.t).expect("kernel invariants hold");
}

/// See CR 302.6: P1 has not controlled it continuously, so it can't attack if this is their turn.
#[test]
fn a_creature_that_comes_back_is_newly_controlled() {
    let (mut g, thief, bear) = kidnapping();
    g.crown(Seat::P1);
    g.resolve(thief, &WHILE_CROWNED, bear);
    g.decide();
    let permanent = g.s.permanent_at(bear).unwrap();
    g.s.set_summoning_sick(permanent, false);
    g.crown(Seat::P2);
    g.decide();
    assert_eq!(g.s.controller(bear), Seat::P1);
    assert!(g.s.object(bear).is_summoning_sick());
}

/// See CR 726.4: "If the monarch leaves the game, the active player becomes the monarch at the same
/// time as that player leaves the game." P0 took a creature that P1 controlled but P2 owns, so it goes
/// back to P2 once P1 has left.
#[test]
fn control_ends_as_the_monarch_leaves_the_game() {
    let (mut g, thief, _) = kidnapping();
    let lent = g.put(Seat::P2, "Test Bear");
    let borrower = g.put(Seat::P1, "Test Bear");
    g.resolve(borrower, &TREASON, lent);
    assert_eq!(g.s.controller(lent), Seat::P1);
    g.crown(Seat::P1);
    g.resolve(thief, &WHILE_CROWNED, lent);
    assert_eq!(g.s.controller(lent), Seat::P0);
    g.concede(Seat::P1);
    g.refresh();
    assert!(g.s.holds_designation(Seat::P0, PlayerDesignation::Monarch));
    assert_eq!(g.s.controller(lent), Seat::P2);
}

/// See CR 726.4: "the next player in turn order who can become the monarch becomes the monarch".
/// P0 is the active player and can't.
#[test]
fn a_leaving_monarchs_crown_passes_over_a_player_who_cannot_take_it() {
    let (mut g, _, _) = kidnapping();
    g.put(Seat::P0, "Test Uncrowned");
    g.refresh();
    g.crown(Seat::P1);
    g.concede(Seat::P1);
    g.refresh();
    assert!(g.s.holds_designation(Seat::P2, PlayerDesignation::Monarch));
}
