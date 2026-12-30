//! Abilities lent with "You may activate each of those abilities only once each turn"
//! ([`Lends::ActivatedOnceEachTurn`]): each kind of mana ability pays once in a payment and once
//! in a turn, and every other ability is offered once in a turn.

use vellum_card::prelude::*;
use vellum_kernel::mana_memory::Keeps;

use super::cast::{Game, index_of};
use crate::facade::card::ObjectAbility;
use crate::facade::continuous;
use crate::facade::ids::Slot;
use crate::facade::{CardTable, Choice, DecisionKind, Opt, Payment, Profile};

static LENT: Lent = Lent {
    from: LentFrom::Graveyards(Filter::Types(Types::ARTIFACT)),
    which: Lends::ActivatedOnceEachTurn,
};

/// "This enchantment has each activated ability of all artifact cards in all graveyards. You may
/// activate each of those abilities only once each turn."
static BORROWER: CardDef = card(
    "Test Limited Borrower",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::Lend(&LENT)],
        })])],
);

/// "{T}: Add {W}."
static TAPS: CardDef = card(
    "Test Taps",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::White))])],
);

/// "Pay 1 life: Add {W}."
static PAYS_LIFE: CardDef = card(
    "Test Pays Life",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::mana(
            Cost::of_parts(&[CostPart::Life(1)]),
            ManaSet::one(ManaColor::White),
        )])],
);

/// "Remove a charge counter from this permanent: Add {W}."
static REMOVES: CardDef = card(
    "Test Removes",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::mana(
            Cost::of_parts(&[CostPart::remove(CounterKind::Charge)]),
            ManaSet::one(ManaColor::White),
        )])],
);

/// "Sacrifice a creature: Add {W}."
static SACRIFICES: CardDef = card(
    "Test Sacrifices",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::mana(
            Cost::of_parts(&[CostPart::sacrifice(Filter::Types(Types::CREATURE))]),
            ManaSet::one(ManaColor::White),
        )])],
);

/// "{0}: You gain 3 life."
static GAINS: CardDef = card(
    "Test Gains",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&gain_life(you(), 3))])],
);

/// "{0}: You gain 1 life. Activate no more than twice each turn."
static TWICE: CardDef = card(
    "Test Twice",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::NONE)
            .effect(&gain_life(you(), 1))
            .activate_twice_each_turn()])],
);

static CREATURE: CardDef = card(
    "Test Fodder",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)],
);

/// "{1}: You gain 5 life." and "{2}: You gain 9 life."
static SPENDER: CardDef = card(
    "Test Spender",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::activated(Cost::mana(mana("{1}"))).effect(&gain_life(you(), 5)),
            Ability::activated(Cost::mana(mana("{2}"))).effect(&gain_life(you(), 9)),
        ])],
);

static CARDS: CardTable = CardTable::new(&[
    &BORROWER,
    &TAPS,
    &PAYS_LIFE,
    &REMOVES,
    &SACRIFICES,
    &GAINS,
    &TWICE,
    &CREATURE,
    &SPENDER,
]);
const DECK: &[(u8, &str)] = &[
    (1, BORROWER.name),
    (2, TAPS.name),
    (2, PAYS_LIFE.name),
    (2, REMOVES.name),
    (2, SACRIFICES.name),
    (2, GAINS.name),
    (2, TWICE.name),
    (12, CREATURE.name),
    (1, SPENDER.name),
];

/// A game in which the player to act has the borrower with three charge counters, the spender,
/// three creatures, and `copies` cards named `donor` in their graveyard, and pays as `payment` says.
fn game(donor: &str, copies: u8, payment: Payment) -> (Game, Slot, Slot) {
    let profile = Profile {
        payment,
        ..Profile::EXACT
    };
    let mut g = Game::with(&CARDS, DECK, profile);
    let borrower = g.give(g.me, BORROWER.name, Zone::Battlefield);
    let spender = g.give(g.me, SPENDER.name, Zone::Battlefield);
    for _ in 0..3 {
        g.give(g.me, CREATURE.name, Zone::Battlefield);
    }
    g.s.board()
        .set_counters(borrower, CounterKind::Charge, 3)
        .unwrap();
    for _ in 0..copies {
        g.give(g.me, donor, Zone::Graveyard);
    }
    continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    g.main(g.me);
    (g, borrower, spender)
}

fn offers(g: &mut Game, slot: Slot, ability: ObjectAbility) -> bool {
    let d = g.current();
    d.kind == DecisionKind::Priority && index_of(&d, Opt::Activate { slot, ability }).is_some()
}

/// Activates `ability` of `slot`, answers each question of its payment with the first choice, and
/// resolves it.
fn activate(g: &mut Game, slot: Slot, ability: ObjectAbility) {
    g.pick(Opt::Activate { slot, ability });
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
    g.pass_both();
}

const ONE: ObjectAbility = ObjectAbility::own(0);
const TWO: ObjectAbility = ObjectAbility::own(1);

/// "If an activated ability has a restriction on its use (for example, “Activate only once each
/// turn”)" (see CR 602.5b), a payment counts one use of it and none after that: whatever its cost
/// is, it pays {1} and not {2}, once each turn.
#[test]
fn each_kind_of_lent_mana_ability_pays_once_each_turn() {
    for payment in [Payment::Greedy, Payment::Manual] {
        for donor in [TAPS.name, PAYS_LIFE.name, REMOVES.name, SACRIFICES.name] {
            pays_once_each_turn(donor, payment);
        }
    }
}

fn pays_once_each_turn(donor: &str, payment: Payment) {
    let (mut g, borrower, spender) = game(donor, 1, payment);
    for turn in 0..2 {
        assert!(
            offers(&mut g, spender, ONE),
            "{donor} pays {{1}} on turn {turn}, {payment:?}"
        );
        assert!(
            !offers(&mut g, spender, TWO),
            "{donor} pays once, not {{2}}, {payment:?}"
        );
        activate(&mut g, spender, ONE);
        g.s.board().set_tapped(borrower, false);
        g.s.empty_mana_pools(Keeps::default());
        assert!(
            !offers(&mut g, spender, ONE),
            "{donor} was used this turn, {payment:?}"
        );
        g.s.begin_turn(&g.t).unwrap();
        g.main(g.me);
    }
}

/// Two copies of one card lend an ability each, and each is limited apart.
#[test]
fn each_copy_lends_a_mana_ability_of_its_own() {
    for donor in [PAYS_LIFE.name, REMOVES.name, SACRIFICES.name] {
        let (mut g, _, spender) = game(donor, 2, Payment::Greedy);
        assert!(
            offers(&mut g, spender, TWO),
            "both abilities of {donor} pay {{2}}"
        );
        activate(&mut g, spender, TWO);
        assert!(!offers(&mut g, spender, ONE), "both of {donor} were used");
    }
}

#[test]
fn a_lent_ability_is_offered_once_each_turn() {
    let (mut g, borrower, _) = game(GAINS.name, 2, Payment::Greedy);
    let (first, second) = (ObjectAbility::Lent(0, 0), ObjectAbility::Lent(0, 1));
    assert!(offers(&mut g, borrower, first));
    g.pick(Opt::Activate {
        slot: borrower,
        ability: first,
    });
    assert!(!offers(&mut g, borrower, first), "used as it is activated");
    assert!(offers(&mut g, borrower, second));
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), 23);
    assert!(!offers(&mut g, borrower, first));
    g.s.begin_turn(&g.t).unwrap();
    g.main(g.me);
    assert!(offers(&mut g, borrower, first));
}

/// Both limits hold, so the stricter one does ([CR 602.5b]): an ability that says "no more than twice
/// each turn" is activated once in a turn when it is lent with "only once each turn".
///
/// [CR 602.5b]: https://yawgatog.com/resources/magic-rules/#R6025b
#[test]
fn a_looser_limit_of_a_lent_ability_does_not_replace_once_each_turn() {
    let (mut g, borrower, _) = game(TWICE.name, 1, Payment::Greedy);
    let lent = ObjectAbility::Lent(0, 0);
    activate(&mut g, borrower, lent);
    assert_eq!(g.s.player(g.me).life(), 21);
    assert!(!offers(&mut g, borrower, lent), "twice is once here");
    g.s.begin_turn(&g.t).unwrap();
    g.main(g.me);
    assert!(offers(&mut g, borrower, lent));
}
