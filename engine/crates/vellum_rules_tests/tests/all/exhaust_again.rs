//! "During your turn, as long as you haven't activated an exhaust ability this turn, you may
//! activate exhaust abilities as though they haven't been activated" (CR 702.177b), for mana
//! abilities: a payment activates at most one that was activated before, and before any other
//! exhaust ability.

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, index_of};
use crate::facade::card::ObjectAbility;
use crate::facade::continuous;
use crate::facade::ids::Slot;
use crate::facade::{CardTable, DecisionKind, Opt, Profile};
use vellum_kernel::memos::AbilityKey;

/// "Exhaust — {T}: Add {W}{W}{W}."
static SOURCE: CardDef = card(
    "Test Exhaust Source",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::tap_for_mana(ManaSet::of(ManaColor::White, 3)).exhaust()])],
);

/// "Exhaust — {1}, {T}: Add {W}{W}{W}."
static PRICED: CardDef = card(
    "Test Priced Exhaust Source",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::mana(
            Cost::of(mana("{1}"), &[CostPart::TAP]),
            ManaSet::of(ManaColor::White, 3),
        )
        .exhaust()])],
);

static AGAIN: CardDef = card(
    "Test Exhaust Again",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::ACTIVATE_EXHAUST_AGAIN),
            when: When::AsUsual,
        })
        .only_if(&Condition::All(&[
            Condition::TurnOf(Players::You),
            Condition::Compare(
                Amount::Tally(Players::You, Tally::ExhaustActivations, Span::ThisTurn),
                Comparison::AtMost,
                Amount::Fixed(0),
            ),
        ]))])],
);

/// "{3}: You gain 1 life." and the same for more mana, and an exhaust ability of {3}.
const fn sink(cost: &'static str) -> [Ability; 1] {
    [Ability::activated(Cost::mana(mana(cost))).effect(&GAIN)]
}
static GAIN: Effect = gain_life(you(), 1);
static THREE: CardDef = card(
    "Test Three",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&const { sink("{3}") })],
);
static FOUR: CardDef = card(
    "Test Four",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&const { sink("{4}") })],
);
static SIX: CardDef = card(
    "Test Six",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&const { sink("{6}") })],
);
static EXHAUSTS: CardDef = card(
    "Test Exhaust Three",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::mana(mana("{3}")))
            .effect(&GAIN)
            .exhaust()])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &SOURCE, &PRICED, &AGAIN, &THREE, &FOUR, &SIX, &EXHAUSTS,
]);
const DECK: &[(u8, &str)] = &[
    (12, LAND.name),
    (3, SOURCE.name),
    (3, PRICED.name),
    (1, AGAIN.name),
    (1, THREE.name),
    (1, FOUR.name),
    (1, SIX.name),
    (1, EXHAUSTS.name),
];

fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, AGAIN.name, Zone::Battlefield);
    g
}

/// A source whose exhaust ability was activated on an earlier turn.
fn spent(g: &mut Game, name: &str) -> Slot {
    let slot = g.give(g.me, name, Zone::Battlefield);
    let key = AbilityKey::of(ObjectAbility::own(0));
    g.s.mark_ability_used_once(slot, key).unwrap();
    slot
}

fn activate(slot: Slot) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    }
}

fn offers(g: &mut Game, slot: Slot) -> bool {
    continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let d = g.current();
    d.kind == DecisionKind::Priority && index_of(&d, activate(slot)).is_some()
}

fn use_it(g: &mut Game, slot: Slot) {
    assert!(offers(g, slot), "payable");
    let life = g.s.player(g.me).life();
    g.pick(activate(slot));
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), life + 1);
}

#[test]
fn a_payment_activates_one_spent_exhaust_ability_again() {
    let mut g = game();
    let first = spent(&mut g, SOURCE.name);
    let second = spent(&mut g, SOURCE.name);
    let four = g.give(g.me, FOUR.name, Zone::Battlefield);
    let three = g.give(g.me, THREE.name, Zone::Battlefield);
    assert!(!offers(&mut g, four), "only one of the two may go again");
    use_it(&mut g, three);
    let tapped = |g: &Game, slot| g.s.object(slot).is_tapped();
    assert!(tapped(&g, first) != tapped(&g, second), "one of them paid");
    assert!(!offers(&mut g, three), "an exhaust ability was activated");
}

#[test]
fn a_spent_exhaust_ability_goes_before_a_fresh_one() {
    let mut g = game();
    let old = spent(&mut g, SOURCE.name);
    let new = g.give(g.me, SOURCE.name, Zone::Battlefield);
    let six = g.give(g.me, SIX.name, Zone::Battlefield);
    use_it(&mut g, six);
    assert!(g.s.object(old).is_tapped() && g.s.object(new).is_tapped());
}

/// The fresh source would have to pay the spent one's {1}, after which it can't go again.
#[test]
fn a_fresh_exhaust_ability_never_pays_for_a_spent_one() {
    let mut g = game();
    spent(&mut g, PRICED.name);
    g.give(g.me, SOURCE.name, Zone::Battlefield);
    let four = g.give(g.me, FOUR.name, Zone::Battlefield);
    assert!(!offers(&mut g, four));
    g.give(g.me, LAND.name, Zone::Battlefield);
    use_it(&mut g, four);
}

#[test]
fn an_exhaust_ability_is_never_paid_with_a_spent_one() {
    let mut g = game();
    spent(&mut g, SOURCE.name);
    let exhausts = g.give(g.me, EXHAUSTS.name, Zone::Battlefield);
    assert!(!offers(&mut g, exhausts), "it has begun before it is paid");
    g.give(g.me, SOURCE.name, Zone::Battlefield);
    use_it(&mut g, exhausts);
}

#[test]
fn nothing_goes_again_in_an_opponents_turn() {
    let mut g = game();
    spent(&mut g, SOURCE.name);
    let three = g.give(g.me, THREE.name, Zone::Battlefield);
    assert!(offers(&mut g, three));
    g.main(g.them);
    g.s.board().set_priority(g.me);
    // The turn was set by hand; a real one begins by finding the rule changes again.
    g.s.forget_derived();
    assert!(!offers(&mut g, three));
}

/// "Activated abilities of enchantments cost {2} more to activate."
static TAX: CardDef = card(
    "Test Activation Tax",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&RuleChange::ability_costs(
            Players::EachPlayer,
            AbilityCost {
                sources: AbilitySources::Matching(Filter::Types(Types::ENCHANTMENT)),
                mana_abilities: true,
                less: 0,
                min_mana: 0,
                more: 2,
                only: CostedAbilities::Any,
                targeting: None,
            },
        ))])],
);
static TAXED_CARDS: CardTable = CardTable::new(&[&LAND, &TAX, &THREE]);

#[test]
fn a_raised_cost_is_paid_and_the_ability_resolves() {
    let deck = &[(12, LAND.name), (2, TAX.name), (2, THREE.name)];
    let mut g = Game::with(&TAXED_CARDS, deck, Profile::EXACT);
    g.give(g.me, TAX.name, Zone::Battlefield);
    let three = g.give(g.me, THREE.name, Zone::Battlefield);
    for _ in 0..4 {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    assert!(
        !offers(&mut g, three),
        "{{3}} and {{2}} more with four lands"
    );
    g.give(g.me, LAND.name, Zone::Battlefield);
    use_it(&mut g, three);
    g.give(g.me, TAX.name, Zone::Battlefield);
    for _ in 0..6 {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    assert!(
        !offers(&mut g, three),
        "each of two makes it cost {{2}} more"
    );
}
