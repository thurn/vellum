//! A player leaves while attackers are declared, where attacking one of the players still in the
//! game costs mana.

use vellum_card::{Governed, Objects, Players, RuleChange, When};

use super::*;

/// "This creature can't attack alone."
static LONER: CardDef = card(
    "Test Loner",
    &[body(
        Keywords::NONE,
        &[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Alone {
                attack: true,
                block: false,
                creatures: Objects::This,
            },
            when: When::AsUsual,
        })],
    )],
);
/// "Creatures can't attack you unless their controller pays {2} for each creature they control
/// that's attacking you."
static TOLL: CardDef = card(
    "Test Toll",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackCost(ManaCost::generic(2)),
            when: When::AsUsual,
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "This creature can't attack unless you return an enchantment you control to its owner's hand."
static PAYER: CardDef = card(
    "Test Payer",
    &[body(
        Keywords::NONE,
        &[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::AttackCostPart {
                creatures: Objects::This,
                cost: &const { CostPart::return_to_hand(Filter::Types(Types::ENCHANTMENT)) },
            },
            when: When::AsUsual,
        })],
    )],
);

static TOLL_CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &LONER, &TOLL]);
static PART_CARDS: CardTable = CardTable::new(&[&LAND, &PAYER, &TOLL]);

const PART_DECK: &Decklist = &[(30, "Test Land"), (10, "Test Payer"), (10, "Test Toll")];

const TOLL_DECK: &Decklist = &[
    (30, "Test Land"),
    (10, "Test Bear"),
    (10, "Test Loner"),
    (10, "Test Toll"),
];

impl Table {
    /// Chooses the creature named `name` as the first attacker.
    fn attack_with(&mut self, name: &str) {
        let d = self.reach(|_, d| d.kind == DecisionKind::Attacker);
        let named = d.candidates.options().position(|o| {
            matches!(o, Opt::Attack { slot, .. } if self.s.definition_name(&self.t, slot) == name)
        });
        self.answer(u16::try_from(named.expect("it can attack")).unwrap());
    }
}

/// CR 508.1c: a creature that can't attack alone was chosen while a second creature could
/// attack P1 for free beside it. P1 leaves as it is asked what it attacks, and P0 has the {2}
/// for one creature to attack P3 but not for two. So it is no longer an attacker, and P0 can
/// still end the declaration.
#[test]
fn a_creature_that_cant_attack_alone_is_let_go_when_its_company_has_nobody_to_attack() {
    let mut g = Table::with(&TOLL_CARDS, TOLL_DECK, TurnStep::BeginningOfCombat);
    g.put(Seat::P0, "Test Land", 2, Zone::Battlefield);
    g.put(Seat::P0, "Test Loner", 1, Zone::Battlefield);
    g.put(Seat::P0, "Test Bear", 1, Zone::Battlefield);
    g.put(Seat::P3, "Test Toll", 1, Zone::Battlefield);
    g.concede(Seat::P2);
    g.attack_with("Test Loner");
    let d = g.decide();
    assert_eq!((d.kind, d.len()), (DecisionKind::AttackTarget, 2), "{d:?}");
    g.concede(Seat::P1);
    let d = g.decide();
    assert_eq!(d.kind, DecisionKind::Attacker);
    assert!(d.candidates.options().any(|o| o == Opt::Done), "{d:?}");
    g.plays_on_without(Seat::P1);
}

/// CR 800.4e: P0 has declared a creature attacking P1 when P1 leaves. P0 has no mana, but owes
/// nothing for it, though attacking P3, the one defending player left, costs {2}.
#[test]
fn an_attacker_of_a_player_who_left_owes_no_cost_to_attack_another() {
    let mut g = Table::with(&TOLL_CARDS, TOLL_DECK, TurnStep::BeginningOfCombat);
    g.put(Seat::P0, "Test Bear", 1, Zone::Battlefield);
    g.put(Seat::P0, "Test Loner", 1, Zone::Battlefield);
    g.put(Seat::P3, "Test Toll", 1, Zone::Battlefield);
    g.concede(Seat::P2);
    g.attack_with("Test Bear");
    let d = g.decide();
    assert_eq!(d.kind, DecisionKind::Attacker, "{d:?}");
    g.concede(Seat::P1);
    g.plays_on_without(Seat::P1);
}

/// P0 chooses which two of three enchantments to return for two attackers, one of which P1 owns, as
/// P1 leaves with it. P0 chooses again among those that are left, and both attack P3.
#[test]
fn a_permanent_chosen_to_pay_for_an_attack_that_leaves_is_chosen_again() {
    let mut g = Table::with(&PART_CARDS, PART_DECK, TurnStep::BeginningOfCombat);
    g.put(Seat::P0, "Test Payer", 2, Zone::Battlefield);
    g.put(Seat::P0, "Test Toll", 2, Zone::Battlefield);
    g.put(Seat::P1, "Test Toll", 1, Zone::Battlefield);
    let borrowed = *g.s.battlefield().last().unwrap();
    g.s.board().set_controller(borrowed, Seat::P0);
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    g.concede(Seat::P2);
    for _ in 0..2 {
        g.attack_with("Test Payer");
        g.reach(|_, d| d.kind == DecisionKind::AttackTarget);
        // P3, the last of the two in turn order.
        g.answer(1);
    }
    let d = g.reach(|p, _| matches!(p, Pending::PayingPartsToAttack { .. }));
    let place = (0..d.len())
        .find(|&i| d.candidates.object(Choice(i as u16)) == Some(borrowed))
        .expect("the borrowed enchantment may pay");
    g.answer(place as u16);
    assert!(
        matches!(g.s.pending(), Pending::PayingPartsToAttack { picked, .. } if !picked.is_empty())
    );
    g.concede(Seat::P1);
    assert!(
        matches!(g.s.pending(), Pending::PayingPartsToAttack { picked, .. } if picked.is_empty())
    );
    g.plays_on_without(Seat::P1);
}
