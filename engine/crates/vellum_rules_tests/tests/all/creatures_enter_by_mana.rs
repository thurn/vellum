//! "Each creature you control enters with an additional +1/+1 counter on it for each mana from an
//! artifact source spent to cast it." (`PaidAmount::ManaSpentFromType` of the permanent entering), with
//! test-only cards. What made the mana is judged as it makes it ([CR 106.3]): "If mana is produced
//! by an ability, the source of that mana is the source of that ability".
//!
//! [CR 106.3]: https://yawgatog.com/resources/magic-rules/#R1063

use vellum_card::{
    Ability, Amount, CardDef, Cost, CostPart, CounterKind, Face, Filter, ManaColor, ManaSet,
    Objects, PaidAmount, Players, Replacement, Types, card, mana,
};

use super::cast::{Game, cast};
use super::events::resolve_all;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Payment, Profile};

static COIN: CardDef = card(
    "Test Coin",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(
            &Replacement::others_enter_with_counters(
                &Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                CounterKind::PlusOne,
                &Amount::Paid(PaidAmount::ManaSpentFromType {
                    objects: Objects::Those,
                    from: Types::ARTIFACT,
                }),
            ),
        )])],
);
const WHITE: Ability = Ability::tap_for_mana(ManaSet::one(ManaColor::White));
static FIELD: CardDef = card(
    "Test Field",
    &[Face::EMPTY.types(Types::LAND).abilities(&[WHITE])],
);
static MYR: CardDef = card(
    "Test Myr",
    &[Face::EMPTY
        .types(Types::ARTIFACT.union(Types::CREATURE))
        .power_toughness(1, 1)
        .abilities(&[WHITE])],
);
/// "{T}, Sacrifice this artifact: Add {W}."
static PETAL: CardDef = card(
    "Test Petal",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::mana(
            Cost::of(mana("{0}"), &[CostPart::TAP, CostPart::SACRIFICE]),
            ManaSet::one(ManaColor::White),
        )])],
);
static GIANT: CardDef = card(
    "Test Giant",
    &[Face::EMPTY
        .cost(mana("{2}{W}"))
        .types(Types::CREATURE)
        .power_toughness(3, 3)],
);
static SHRINE: CardDef = card(
    "Test Shrine",
    &[Face::EMPTY.cost(mana("{W}")).types(Types::ENCHANTMENT)],
);

static CARDS: CardTable = CardTable::new(&[&COIN, &FIELD, &MYR, &PETAL, &GIANT, &SHRINE]);
const DECK: &Decklist = &[
    (4, COIN.name),
    (12, FIELD.name),
    (8, MYR.name),
    (8, PETAL.name),
    (8, GIANT.name),
    (4, SHRINE.name),
];
const PROFILES: [Profile; 2] = [
    Profile::EXACT,
    Profile {
        payment: Payment::Greedy,
        ..Profile::EXACT
    },
];

fn with(profile: Profile, coins: usize, sources: &[&CardDef]) -> Game {
    let mut g = Game::with(&CARDS, DECK, profile);
    for _ in 0..coins {
        g.give(g.me, COIN.name, Zone::Battlefield);
    }
    for source in sources {
        g.give(g.me, source.name, Zone::Battlefield);
    }
    g
}

/// Casts the card named `name` and returns how many +1/+1 counters it enters with.
fn counters(g: &mut Game, name: &str) -> (Slot, u64) {
    let spell = g.give(g.me, name, Zone::Hand);
    g.pick(cast(spell));
    if g.current().kind == DecisionKind::PaymentPlan {
        g.pick(Opt::Plan(0));
    }
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.object(spell).zone(), Zone::Battlefield);
    let count = g.s.counters_of(spell, CounterKind::PlusOne);
    (spell, vellum_kernel::UnsignedNumber::to_u64(count))
}

/// The payment takes the artifacts' mana first. A sacrificed artifact was one as it made its mana,
/// and an artifact creature is an artifact.
#[test]
fn each_mana_from_an_artifact_is_one_counter() {
    for profile in PROFILES {
        for (sources, expected) in [
            (&[&FIELD, &FIELD, &FIELD][..], 0),
            (&[&FIELD, &FIELD, &FIELD, &MYR], 1),
            (&[&PETAL, &MYR, &FIELD], 2),
            (&[&PETAL, &PETAL, &PETAL], 3),
        ] {
            let mut g = with(profile, 1, sources);
            assert_eq!(counters(&mut g, GIANT.name).1, expected, "{profile:?}");
        }
    }
}

#[test]
fn two_such_permanents_each_give_the_counters() {
    let mut g = with(Profile::EXACT, 2, &[&PETAL, &MYR, &FIELD]);
    assert_eq!(counters(&mut g, GIANT.name).1, 4);
}

/// The number is of the mana spent on that permanent alone, and one that is no creature gets none.
#[test]
fn a_noncreature_permanent_gets_none() {
    let mut g = with(Profile::EXACT, 1, &[&PETAL]);
    assert_eq!(counters(&mut g, SHRINE.name).1, 0);
}
