//! "If this creature was kicked, it enters with two +1/+1 counters on it and with "[ability]"" and
//! "with flying and with X +1/+1 counters on it, where X is the discarded card's mana value"
//! ([CR 614.1c]), with test-only cards. What it gains lasts for as long as it stays.
//!
//! [CR 614.1c]: https://yawgatog.com/resources/magic-rules/#R6141c

use vellum_card::prelude::*;
use vellum_card::{CastingOption, Castings};

use super::super::LAND;
use super::super::cast::{Game, cast};
use super::plus_one;
use crate::facade::card::FaceIx;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};

const fn kicker(parts: &'static [CostPart]) -> CastingOption {
    CastingOption::Kicker {
        cost: ManaCost::NONE,
        min_x: 0,
        parts,
    }
}

/// Two kickers. With the first it enters with two +1/+1 counters and with "When this creature
/// enters, you gain 3 life.", and with the second with a +1/+1 counter and with flying.
static VOLVER: CardDef = card(
    "Test Volver",
    &[Face {
        casting: &[kicker(&[CostPart::Life(1)]), kicker(&[CostPart::Life(1)])],
        ..FREE
    }
    .types(Types::CREATURE)
    .power_toughness(1, 1)
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters_and_ability(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
            0,
        ))
        .only_if(&Condition::Paid(CastingKind::Kicker)),
        Ability::replacing(&Replacement::enters_with_counters_and(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
            Keywords::FLYING,
        ))
        .only_if(&Condition::Paid(CastingKind::SecondKicker)),
    ])
    .grants(&[Ability::triggered(&Trigger::ENTERS).effect(&gain_life(you(), 3))])],
);

/// "Kicker—Discard a card. If this creature was kicked, it enters with flying and with X +1/+1
/// counters on it, where X is the discarded card's mana value."
static PET: CardDef = card(
    "Test Pet",
    &[Face {
        casting: &[kicker(&[CostPart::discard(Filter::Any)])],
        ..FREE
    }
    .types(Types::CREATURE)
    .power_toughness(2, 2)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters_and(
        CounterKind::PlusOne,
        &Amount::ManaValue(Objects::Paid(CostAction::Discard)),
        Keywords::FLYING,
    ))
    .only_if(&Condition::Paid(CastingKind::Kicker))])],
);

/// "Creatures you control enter as a copy of this creature.", with the first kicker of the volver.
static ESSENCE: CardDef = card(
    "Test Essence",
    &[Face {
        casting: &[kicker(&[CostPart::Life(1)])],
        ..FREE
    }
    .types(Types::CREATURE)
    .power_toughness(6, 6)
    .abilities(&[
        Ability::replacing(&Replacement::enter_as_copies_of_this(&Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        Ability::replacing(&Replacement::enters_with_counters_and_ability(
            CounterKind::PlusOne,
            &Amount::Fixed(2),
            0,
        ))
        .only_if(&Condition::Paid(CastingKind::Kicker)),
    ])
    .grants(&[Ability::triggered(&Trigger::ENTERS).effect(&gain_life(you(), 3))])],
);

/// "All creatures lose all abilities."
static PLAIN: CardDef = card(
    "Test Plain",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::Types(Types::CREATURE),
            },
            condition: None,
            modifications: &[Modification::LoseAllAbilities],
        })])],
);
/// "Exile a card instead of putting it into a graveyard."
static VOID: CardDef = card(
    "Test Void",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&Replacement::put_into(
            &Filter::Any,
            Zone::Graveyard,
            Zone::Exile,
        ))])],
);
static TWIN: CardDef = card(
    "Test Twin",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&copy_spell_keeping_targets(target()))])],
);
static MIRROR: CardDef = card(
    "Test Mirror",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&create_copy(you(), target()))])],
);
/// {X}{G}{G}, whose X is 0 in a hand.
static HYDRA: CardDef = card(
    "Test Hydra",
    &[Face::EMPTY
        .cost(mana("{X}{G}{G}"))
        .types(Types::CREATURE)
        .power_toughness(1, 1)],
);
/// Halves of {1}{G} and {3}{G}.
static SPLIT: CardDef = CardDef {
    name: "Test Left // Test Right",
    shape: vellum_card::definition::Shape::Split { fuse: false },
    faces: &[
        half("Test Left", mana("{1}{G}")),
        half("Test Right", mana("{3}{G}")),
    ],
    tokens: &[],
};

const fn half(name: &'static str, cost: ManaCost) -> Face {
    Face {
        name,
        ..Face::EMPTY.cost(cost).types(Types::SORCERY)
    }
    .abilities(&const { [Ability::spell().effect(&const { gain_life(you(), 1) })] })
}

static CARDS: CardTable = CardTable::new(&[
    &LAND, &VOLVER, &PET, &PLAIN, &VOID, &TWIN, &MIRROR, &HYDRA, &SPLIT, &ESSENCE,
]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (4, VOLVER.name),
    (4, PET.name),
    (2, PLAIN.name),
    (2, VOID.name),
    (2, TWIN.name),
    (2, MIRROR.name),
    (2, HYDRA.name),
    (2, ESSENCE.name),
    (2, SPLIT.name),
];

const FIRST: Castings = Castings::only(0);
const SECOND: Castings = Castings::only(1);
const BOTH: Castings = Castings::only(0).with(1);

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Casts a card named `name` with these kickers, which stays on the stack.
fn kicked(g: &mut Game, name: &str, costs: Castings) -> Slot {
    let slot = g.give(g.me, name, Zone::Hand);
    g.pick(Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs,
    });
    slot
}

/// Passes until the stack is empty, and gives what it did to the life total of the starting player.
fn settle(g: &mut Game) -> i64 {
    let before = life(g);
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
    life(g) - before
}

fn life(g: &Game) -> i64 {
    i64::from(g.s.player(g.me).life())
}

fn flies(g: &mut Game, slot: Slot) -> bool {
    g.current();
    g.s.keywords(&g.t, slot).contains(Keywords::FLYING)
}

/// How many abilities the permanent has.
fn abilities(g: &mut Game, slot: Slot) -> usize {
    g.current();
    g.s.abilities(&g.t, slot).count()
}

/// The token that is on the battlefield.
fn token(g: &Game) -> Slot {
    let mut tokens =
        (g.s.battlefield().iter().copied()).filter(|&slot| g.s.object(slot).is_token());
    let token = tokens.next().expect("a token");
    assert!(tokens.next().is_none());
    token
}

/// Each kicker gives its own counters and ability. An ability that looks for the permanent as it
/// enters sees it (see CR 603.6d), so the one it enters with triggers.
#[test]
fn each_kicker_gives_its_counters_and_its_ability() {
    for (costs, counters, gained, flying) in [
        (Castings::NONE, 0, 0, false),
        (FIRST, 2, 3, false),
        (SECOND, 1, 0, true),
        (BOTH, 3, 3, true),
    ] {
        let mut g = game();
        let volver = kicked(&mut g, VOLVER.name, costs);
        assert_eq!(settle(&mut g), gained, "{costs:?}");
        assert_eq!(plus_one(&g, volver), counters, "{costs:?}");
        assert_eq!(flies(&mut g, volver), flying, "{costs:?}");
    }
}

/// An effect that begins later removes what it entered with. One that was there first removes the
/// replacement effect itself (see CR 614.12), so it enters with nothing.
#[test]
fn losing_all_abilities_removes_the_one_it_entered_with() {
    let mut g = game();
    let volver = kicked(&mut g, VOLVER.name, BOTH);
    settle(&mut g);
    assert_eq!(abilities(&mut g, volver), 3, "two printed and one gained");
    let plain = g.give(g.me, PLAIN.name, Zone::Hand);
    g.pick(cast(plain));
    settle(&mut g);
    assert_eq!(abilities(&mut g, volver), 0);
    assert!(!flies(&mut g, volver));
    assert_eq!(plus_one(&g, volver), 3);

    let second = kicked(&mut g, VOLVER.name, BOTH);
    assert_eq!(settle(&mut g), 0);
    assert_eq!(plus_one(&g, second), 0);
    assert_eq!(abilities(&mut g, second), 0);
}

/// A copy of the permanent was not kicked, and what it entered with is no copiable value. The token
/// that a copy of the kicked spell becomes was kicked (see CR 707.10).
#[test]
fn a_copy_of_the_spell_was_kicked_and_a_copy_of_the_permanent_was_not() {
    let mut g = game();
    kicked(&mut g, VOLVER.name, BOTH);
    settle(&mut g);
    let mirror = g.give(g.me, MIRROR.name, Zone::Hand);
    g.pick(cast(mirror));
    assert_eq!(settle(&mut g), 0);
    let copy = token(&g);
    assert_eq!(plus_one(&g, copy), 0);
    assert_eq!(abilities(&mut g, copy), 2, "only the printed ones");
    assert!(!flies(&mut g, copy));

    let mut g = game();
    kicked(&mut g, VOLVER.name, BOTH);
    let twin = g.give(g.me, TWIN.name, Zone::Hand);
    g.pick(cast(twin));
    assert_eq!(settle(&mut g), 6, "both creatures trigger");
    let copy = token(&g);
    assert_eq!(plus_one(&g, copy), 3);
    assert!(flies(&mut g, copy));
}

/// A kicked creature that enters as a copy of another card paid its own kicker, not the copied one
/// (see CR 607.2a), so it enters with neither the counters nor the ability of the copied card.
#[test]
fn a_kicked_creature_that_enters_as_a_copy_has_neither() {
    let mut g = game();
    g.give(g.me, ESSENCE.name, Zone::Battlefield);
    let pet = discards(&mut g, HYDRA.name, Zone::Graveyard);
    assert_eq!(settle(&mut g), 0);
    assert_eq!(plus_one(&g, pet), 0);
    assert_eq!(abilities(&mut g, pet), 2, "only what it copied");
}

/// Casts the discarding creature by discarding a card named `discarded`, which goes to `went`.
fn discards(g: &mut Game, discarded: &str, went: Zone) -> Slot {
    let card = g.give(g.me, discarded, Zone::Hand);
    let pet = kicked(g, PET.name, FIRST);
    if g.current().kind == DecisionKind::ChooseObject {
        g.pick_object(card);
    }
    assert_eq!(g.s.object(card).zone(), went);
    pet
}

/// X is the mana value the card had in the hand (see CR 608.2h), wherever it went: X is 0 there
/// (see CR 202.3e), and a split card has the mana cost of both halves (see CR 709.4b).
#[test]
fn it_counts_the_mana_value_of_the_card_its_kicker_discarded() {
    for (discarded, counters) in [
        (LAND.name, 0),
        (HYDRA.name, 2),
        (SPLIT.name, 6),
        (VOLVER.name, 0),
    ] {
        for exiled in [false, true] {
            let mut g = game();
            if exiled {
                g.give(g.me, VOID.name, Zone::Battlefield);
            }
            let went = if exiled { Zone::Exile } else { Zone::Graveyard };
            let pet = discards(&mut g, discarded, went);
            settle(&mut g);
            assert_eq!(plus_one(&g, pet), counters, "{discarded} {exiled}");
            assert!(flies(&mut g, pet));
        }
    }
    let mut g = game();
    let pet = kicked(&mut g, PET.name, Castings::NONE);
    settle(&mut g);
    assert_eq!(plus_one(&g, pet), 0);
    assert!(!flies(&mut g, pet));
}

/// The copy uses the card discarded for the original (see CR 707.10).
#[test]
fn a_copy_of_the_spell_counts_the_same_discarded_card() {
    let mut g = game();
    let pet = discards(&mut g, HYDRA.name, Zone::Graveyard);
    let twin = g.give(g.me, TWIN.name, Zone::Hand);
    g.pick(cast(twin));
    settle(&mut g);
    let copy = token(&g);
    assert_eq!([plus_one(&g, pet), plus_one(&g, copy)], [2, 2]);
    assert!(flies(&mut g, copy));
}
