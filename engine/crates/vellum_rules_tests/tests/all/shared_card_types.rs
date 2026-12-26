//! What shares a card type with the cards exiled with a permanent, with test-only cards that each
//! exile a card from a graveyard as they enter: "Whenever you play a land or cast a spell, if it
//! shares a card type with the exiled card" ([`Condition::Is`] of [`Objects::TriggeredOn`]), "Once
//! each turn, you may cast a spell from the top of your library if it shares a card type with a
//! card exiled with this creature" ([`Governed::CastFromLibraryTopOnceEachTurn`]) and "Spells you
//! cast cost {1} less to cast for each card type they share with cards exiled with this creature"
//! ([`SpellCost::LessPerSharedCardType`]).

use vellum_card::prelude::*;
use vellum_card::{AbilityIx, ObjectAbility};

use super::LAND;
use super::cast::{BEAR, Game, PONDER, cast};
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::Zone as In;
use crate::facade::{CardTable, Decklist, Opt, Profile};

static EXILE_A_CARD: Effect = sequence(&[
    choose(
        you(),
        Objects::All {
            zone: Zone::Graveyard,
            filter: Filter::Any,
        },
        Prompt::new(Purpose::Choose).most(1),
    ),
    exile_linked(those()),
]);

const SHARES: Filter = Filter::SharesCardTypeWith(&Objects::ExiledWithThis);

/// Cemetery Protector, gaining 1 life for its token.
static WATCHER: CardDef = card(
    "Test Watcher",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[
            when_enters(&EXILE_A_CARD),
            Ability::triggered(&Trigger::plays_from(Players::You, ZoneSet::ALL))
                .only_if(&Condition::Is(Objects::TriggeredOn, SHARES))
                .effect(&gain_life(you(), 1)),
        ])],
);

/// Cemetery Illuminator.
static PERMIT: CardDef = card(
    "Test Permit",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[
            when_enters(&EXILE_A_CARD),
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::CastFromLibraryTopOnceEachTurn { spells: SHARES },
                when: When::AsUsual,
            }),
        ])],
);

/// Cemetery Prowler.
static DISCOUNT: CardDef = card(
    "Test Discount",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[
            when_enters(&EXILE_A_CARD),
            Ability::rule_change(&RuleChange::spell_costs(
                Players::You,
                Filter::Any,
                SpellCost::LessPerSharedCardType(&Objects::ExiledWithThis),
            )),
        ])],
);

/// A land with "Sacrifice this land: You gain 10 life."
static LEAVING: CardDef = card(
    "Test Leaving Land",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[
            Ability::activated(Cost::of(ManaCost::NONE, &[CostPart::SACRIFICE]))
                .effect(&gain_life(you(), 10)),
        ])],
);

/// An artifact creature that costs {4}.
static GOLEM: CardDef = card(
    "Test Golem",
    &[Face::EMPTY
        .cost(mana("{4}"))
        .types(Types::ARTIFACT.union(Types::CREATURE))
        .power_toughness(1, 1)],
);

/// An artifact that costs {4}.
static RELIC: CardDef = card(
    "Test Relic",
    &[Face::EMPTY.cost(mana("{4}")).types(Types::ARTIFACT)],
);

/// A free sorcery: "Until end of turn, you may cast creature spells from the top of your library."
static OPENING: CardDef = card(
    "Test Opening",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::CastFromLibraryTop {
                    spells: Filter::Types(Types::CREATURE),
                    pay_life: false,
                },
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])],
);

static CARDS: CardTable = CardTable::new(&[
    &OPENING, &LAND, &BEAR, &PONDER, &WATCHER, &PERMIT, &DISCOUNT, &LEAVING, &GOLEM, &RELIC,
]);

const DECK: &Decklist = &[
    (20, "Test Land"),
    (6, "Test Bear"),
    (4, "Test Ponder"),
    (2, "Test Watcher"),
    (3, "Test Permit"),
    (3, "Test Discount"),
    (2, "Test Leaving Land"),
    (2, "Test Opening"),
    (6, "Test Golem"),
    (6, "Test Relic"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn life(g: &Game, player: Seat) -> i64 {
    i64::from(g.s.player(player).life())
}

/// Casts `name`, which exiles `exiled`, the one card in a graveyard.
fn enters_exiling(g: &mut Game, name: &str, exiled: &str) -> Slot {
    let card = g.give(g.them, exiled, In::Graveyard);
    let spell = g.give(g.me, name, In::Hand);
    g.pick(cast(spell));
    g.pass_both();
    g.pass_both();
    assert_eq!(g.s.object(card).zone(), In::Exile, "{name} exiled {exiled}");
    spell
}

fn lands(g: &mut Game, count: usize) {
    for _ in 0..count {
        g.give(g.me, LAND.name, In::Battlefield);
    }
}

/// The trigger asks again as it resolves (see CR 603.4), of the land as it last was on the
/// battlefield (see CR 608.2h).
#[test]
fn a_land_that_left_in_response_still_shares_its_card_type() {
    let mut g = game();
    enters_exiling(&mut g, WATCHER.name, LAND.name);
    let before = life(&g, g.me);
    let land = g.give(g.me, LEAVING.name, In::Hand);
    g.pick(Opt::PlayLand(land));
    assert_eq!(g.s.stack().len(), 1, "the trigger");
    g.pick(Opt::Activate {
        slot: land,
        ability: ObjectAbility::Own(AbilityIx::new(0)),
    });
    assert_eq!(g.s.object(land).zone(), In::Graveyard);
    g.pass_both();
    g.pass_both();
    assert_eq!(life(&g, g.me) - before, 11);
}

#[test]
fn a_spell_or_land_of_no_shared_card_type_does_not_trigger() {
    let mut g = game();
    enters_exiling(&mut g, WATCHER.name, RELIC.name);
    lands(&mut g, 3);
    let land = g.give(g.me, LAND.name, In::Hand);
    g.pick(Opt::PlayLand(land));
    assert_eq!(g.s.stack().len(), 0);
    let bear = g.give(g.me, BEAR.name, In::Hand);
    g.pick(cast(bear));
    assert_eq!(g.s.stack().len(), 1, "the spell alone");
}

/// Each permanent permits only what shares a type with the cards exiled with itself, and using
/// one leaves the other for this turn.
#[test]
fn each_permanent_permits_a_cast_for_the_cards_exiled_with_it() {
    let mut g = game();
    enters_exiling(&mut g, PERMIT.name, PONDER.name);
    enters_exiling(&mut g, PERMIT.name, BEAR.name);
    lands(&mut g, 10);
    let relic = g.on_top(g.me, RELIC.name);
    assert!(!g.offers_cast(relic), "no artifact card is exiled");
    let first = g.on_top(g.me, BEAR.name);
    g.pick(cast(first));
    g.pass_both();
    let second = g.on_top(g.me, BEAR.name);
    assert!(!g.offers_cast(second), "the creature permission is used");
    let sorcery = g.on_top(g.me, OPENING.name);
    assert!(g.offers_cast(sorcery), "the sorcery permission is not");
}

/// Of two permanents that both permit a cast, the one that permits less is used.
#[test]
fn the_permanent_with_fewer_types_is_used_first() {
    let mut g = game();
    enters_exiling(&mut g, PERMIT.name, GOLEM.name);
    enters_exiling(&mut g, PERMIT.name, RELIC.name);
    lands(&mut g, 8);
    let relic = g.on_top(g.me, RELIC.name);
    g.pick(cast(relic));
    g.pass_both();
    let bear = g.on_top(g.me, BEAR.name);
    assert!(g.offers_cast(bear), "the creature permission is unused");
}

/// A permission that a resolved effect gives has no permanent that makes it. A cast it permits
/// leaves the permission for one cast each turn unused.
#[test]
fn an_effects_permission_is_used_before_one_for_each_turn() {
    let mut g = game();
    enters_exiling(&mut g, PERMIT.name, GOLEM.name);
    lands(&mut g, 8);
    let opening = g.give(g.me, OPENING.name, In::Hand);
    g.pick(cast(opening));
    g.pass_both();
    let bear = g.on_top(g.me, BEAR.name);
    g.pick(cast(bear));
    g.pass_both();
    let relic = g.on_top(g.me, RELIC.name);
    assert!(
        g.offers_cast(relic),
        "only the permanent permits an artifact"
    );
}

/// The opponent of the permanent's controller casts nothing from their library.
#[test]
fn only_the_controller_casts_from_the_library() {
    let mut g = game();
    enters_exiling(&mut g, PERMIT.name, RELIC.name);
    let them = g.them;
    g.main(them);
    for _ in 0..4 {
        g.give(them, LAND.name, In::Battlefield);
    }
    let relic = g.on_top(them, RELIC.name);
    assert!(!g.offers_cast(relic));
}

/// Whether `name` can be cast from hand with `count` lands and [`DISCOUNT`] with `exiled`.
fn castable(name: &str, exiled: &[&str], count: usize) -> bool {
    let mut g = game();
    let discount = g.give(g.me, DISCOUNT.name, In::Hand);
    let (first, rest) = exiled.split_first().expect("a card to exile");
    let card = g.give(g.them, first, In::Graveyard);
    g.pick(cast(discount));
    g.pass_both();
    g.pass_both();
    assert_eq!(g.s.object(card).zone(), In::Exile);
    for more in rest {
        enters_exiling(&mut g, DISCOUNT.name, more);
    }
    lands(&mut g, count);
    let spell = g.give(g.me, name, In::Hand);
    g.offers_cast(spell)
}

/// {4} costs {1} less for each type shared, however many cards have it.
#[test]
fn a_spell_costs_less_for_each_card_type_it_shares() {
    assert!(castable(GOLEM.name, &[GOLEM.name], 2), "two types");
    assert!(!castable(GOLEM.name, &[GOLEM.name], 1));
    assert!(castable(GOLEM.name, &[RELIC.name], 3), "one type");
    assert!(!castable(GOLEM.name, &[RELIC.name], 2));
    assert!(castable(RELIC.name, &[GOLEM.name], 3), "one type");
    assert!(!castable(RELIC.name, &[GOLEM.name], 2));
    assert!(!castable(RELIC.name, &[BEAR.name], 3), "no type");
}

/// Two permanents each reduce the cost for the cards exiled with them. {1}{W} keeps its {W}.
#[test]
fn two_reductions_add_up_and_leave_colored_mana() {
    assert!(castable(GOLEM.name, &[RELIC.name, GOLEM.name], 1));
    assert!(castable(BEAR.name, &[BEAR.name, BEAR.name], 1));
    assert!(!castable(BEAR.name, &[BEAR.name, BEAR.name], 0));
}
