//! Mana counted by the card type of what made it (`Amount::ManaSpentFromType`), as "Whenever you cast
//! a creature spell, if three or more mana from creatures was spent to cast it, draw a card."
//! ([CR 106.3]): "the source of that mana is the source of that ability".
//!
//! [CR 106.3]: https://yawgatog.com/resources/magic-rules/#R1063

use vellum_card::effect::build::{counter, gain_life, target, you};
use vellum_card::{
    Ability, AlsoPays, Amount, CardDef, Comparison, Condition, Cost, CostPart, Face, Filter,
    ManaColor, ManaRestriction, ManaSet, Objects, Players, TargetSpec, Trigger, Types, ZoneSet,
    card, mana,
};

use super::cast::{Game, cast};
use super::events::resolve_all;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Payment, Profile};

const THREE: Condition = Condition::Compare(
    Amount::ManaSpentFromType {
        objects: Objects::TriggeredOn,
        from: Types::CREATURE,
    },
    Comparison::AtLeast,
    Amount::Fixed(3),
);

/// "Whenever you cast a creature spell, if three or more mana from creatures was spent to cast it,
/// you gain 1 life."
static KEEPER: CardDef = card(
    "Test Keeper",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::CREATURE),
        ))
        .only_if(&THREE)
        .effect(&gain_life(you(), 1))])],
);

const WHITE: Ability = Ability::tap_for_mana(ManaSet::one(ManaColor::White));

static FOR_CREATURES: ManaRestriction = ManaRestriction {
    cast: Filter::Types(Types::CREATURE),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

const BODY: Face = Face::EMPTY.types(Types::CREATURE).power_toughness(1, 1);

static ELF: CardDef = card("Test Elf", &[BODY.abilities(&[WHITE])]);

/// Its mana may be spent only to cast a creature spell.
static SHEPHERD: CardDef = card(
    "Test Shepherd",
    &[BODY.abilities(&[WHITE.spent_only(&FOR_CREATURES)])],
);

/// "Sacrifice this creature: Add {W}."
static OFFERING: CardDef = card(
    "Test Offering",
    &[BODY.abilities(&[Ability::mana(
        Cost::of(mana("{0}"), &[CostPart::SACRIFICE]),
        ManaSet::one(ManaColor::White),
    )])],
);

static FIELD: CardDef = card(
    "Test Field",
    &[Face::EMPTY.types(Types::LAND).abilities(&[WHITE])],
);

static GIANT: CardDef = card("Test Giant", &[BODY.cost(mana("{2}{W}"))]);

/// A {2}{W} sorcery that does nothing.
static RITE: CardDef = card(
    "Test Rite",
    &[Face::EMPTY
        .cost(mana("{2}{W}"))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell()])],
);

/// {0}: "Counter target spell."
static DENIAL: CardDef = card(
    "Test Denial",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&counter(target()))])],
);

static CARDS: CardTable = CardTable::new(&[
    &KEEPER, &ELF, &SHEPHERD, &OFFERING, &FIELD, &GIANT, &RITE, &DENIAL,
]);

const DECK: &Decklist = &[
    (4, KEEPER.name),
    (8, ELF.name),
    (8, SHEPHERD.name),
    (8, OFFERING.name),
    (8, FIELD.name),
    (8, GIANT.name),
    (4, RITE.name),
    (4, DENIAL.name),
];

const GREEDY: Profile = Profile {
    payment: Payment::Greedy,
    ..Profile::EXACT
};

/// A game in which the starting player controls the enchantment and `sources`.
fn with(profile: Profile, sources: &[&str]) -> Game {
    let mut g = Game::with(&CARDS, DECK, profile);
    g.give(g.me, KEEPER.name, Zone::Battlefield);
    for source in sources {
        g.give(g.me, source, Zone::Battlefield);
    }
    g
}

/// Casts the card named `name` with the first payment offered.
fn casts(g: &mut Game, name: &str) -> Slot {
    let spell = g.give(g.me, name, Zone::Hand);
    g.pick(cast(spell));
    if g.current().kind == DecisionKind::PaymentPlan {
        g.pick(Opt::Plan(0));
    }
    spell
}

/// How much life its controller gains from casting the card named `name`.
fn gained(g: &mut Game, name: &str) -> i64 {
    let before = g.s.player(g.me).life();
    casts(g, name);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    i64::from(g.s.player(g.me).life() - before)
}

/// The payment takes the creatures' mana before the lands', and three of it is enough.
#[test]
fn a_creature_spell_paid_for_by_three_creatures_counts() {
    for profile in [Profile::EXACT, GREEDY] {
        let mut g = with(
            profile,
            &[
                FIELD.name, FIELD.name, FIELD.name, ELF.name, ELF.name, ELF.name,
            ],
        );
        assert_eq!(gained(&mut g, GIANT.name), 1, "{profile:?}");
    }
}

/// Two mana from creatures and one from a land is not enough.
#[test]
fn two_mana_from_creatures_is_too_little() {
    let mut g = with(Profile::EXACT, &[FIELD.name, ELF.name, ELF.name]);
    assert_eq!(gained(&mut g, GIANT.name), 0);
}

/// A spell the ability is not about reads nothing, and pays with whatever it did before.
#[test]
fn a_noncreature_spell_does_not_count() {
    let mut g = with(Profile::EXACT, &[ELF.name, ELF.name, ELF.name]);
    assert_eq!(gained(&mut g, RITE.name), 0);
}

/// Another player's creature spell is none of "you cast".
#[test]
fn an_opponents_spell_does_not_count() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.them, KEEPER.name, Zone::Battlefield);
    for _ in 0..3 {
        g.give(g.me, ELF.name, Zone::Battlefield);
    }
    let before = g.s.player(g.them).life();
    casts(&mut g, GIANT.name);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.player(g.them).life(), before);
}

/// Mana whose spending is restricted, and mana from a creature sacrificed for it, are from
/// creatures too.
#[test]
fn restricted_mana_and_a_sacrificed_creature_count() {
    let mut g = with(
        Profile::EXACT,
        &[SHEPHERD.name, SHEPHERD.name, OFFERING.name],
    );
    assert_eq!(gained(&mut g, GIANT.name), 1);
}

/// Two of the enchantment each see the same mana.
#[test]
fn two_abilities_each_count() {
    let mut g = with(Profile::EXACT, &[KEEPER.name, ELF.name, ELF.name, ELF.name]);
    assert_eq!(gained(&mut g, GIANT.name), 2);
}

/// The ability checks its condition again as it resolves ([CR 603.4]): "it checks the stated
/// condition again as it resolves". A spell countered in response was still cast with that mana
/// (see CR 608.2h).
///
/// [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
#[test]
fn the_number_outlives_a_countered_spell() {
    let mut g = with(Profile::EXACT, &[ELF.name; 3]);
    let before = g.s.player(g.me).life();
    let denial = g.give(g.me, DENIAL.name, Zone::Hand);
    let giant = casts(&mut g, GIANT.name);
    g.pick(cast(denial));
    if g.current().kind == DecisionKind::Target {
        g.pick_object(giant);
    }
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.object(giant).zone(), Zone::Graveyard);
    assert_eq!(g.s.player(g.me).life(), before + 1);
}
