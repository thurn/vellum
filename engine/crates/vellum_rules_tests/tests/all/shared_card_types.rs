//! What shares a card type with the cards exiled with a permanent, with test-only cards that each
//! exile a card from a graveyard as they enter: "Whenever you play a land or cast a spell, if it
//! shares a card type with the exiled card" ([`Condition::Is`] of [`Objects::TriggeredOn`]), "Once
//! each turn, you may cast a spell from the top of your library if it shares a card type with a
//! card exiled with this creature" ([`Governed::CastFromLibraryTopOnceEachTurn`]) and "Spells you
//! cast cost {1} less to cast for each card type they share with cards exiled with this creature"
//! ([`SpellCost::LessPerSharedCardType`]), and "Spells you cast that share a card type with the
//! exiled card cost {2} less to cast" ([`Governed::SpellCosts`]).

use vellum_card::prelude::*;
use vellum_card::{AbilityIx, ObjectAbility, Purpose};

use super::LAND;
use super::cast::{BEAR, Game, PONDER, cast};
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone as In;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, Decklist, Opt, Profile};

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

/// [`WATCHER`], asking of the card behind the spell or land.
static CARD_WATCHER: CardDef = card(
    "Test Card Watcher",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[
            when_enters(&EXILE_A_CARD),
            Ability::triggered(&Trigger::plays_from(Players::You, ZoneSet::ALL))
                .only_if(&Condition::CardIs(Objects::TriggeredOn, SHARES))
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

/// Semblance Anvil: "Spells you cast that share a card type with the exiled card cost {2} less to
/// cast."
static ANVIL: CardDef = card(
    "Test Anvil",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[
            when_enters(&EXILE_A_CARD),
            Ability::rule_change(&RuleChange::spell_costs(
                Players::You,
                SHARES,
                SpellCost::Less(2),
            )),
        ])],
);

/// "Creature spells you cast that share a card type with the exiled card cost {2} less to cast."
static CREATURE_ANVIL: CardDef = card(
    "Test Creature Anvil",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[
            when_enters(&EXILE_A_CARD),
            Ability::rule_change(&RuleChange::spell_costs(
                Players::You,
                Filter::All(&[Filter::Types(Types::CREATURE), SHARES]),
                SpellCost::Less(2),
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

static LANTERN: CardDef = card(
    "Test Lantern",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ARTIFACT.union(Types::ENCHANTMENT))],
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
    &OPENING,
    &LAND,
    &BEAR,
    &PONDER,
    &WATCHER,
    &PERMIT,
    &DISCOUNT,
    &LEAVING,
    &GOLEM,
    &RELIC,
    &LANTERN,
    &ANVIL,
    &CREATURE_ANVIL,
    &CARD_WATCHER,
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
    (2, "Test Lantern"),
    (10, "Test Anvil"),
    (1, "Test Creature Anvil"),
    (2, "Test Card Watcher"),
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

/// A sorcery's type is above the byte that holds the permanent types.
#[test]
fn a_card_shares_a_card_type_with_the_exiled_card() {
    let mut g = game();
    enters_exiling(&mut g, CARD_WATCHER.name, PONDER.name);
    lands(&mut g, 3);
    let bear = g.give(g.me, BEAR.name, In::Hand);
    g.pick(cast(bear));
    assert_eq!(g.s.stack().len(), 1, "a creature shares no type");
    g.pass_both();
    let sorcery = g.give(g.me, OPENING.name, In::Hand);
    g.pick(cast(sorcery));
    assert_eq!(g.s.stack().len(), 2, "the spell and the trigger");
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

/// The permanents whose permissions the question after the cast of `card` offers, if one is asked.
fn permitters(g: &mut Game, card: Slot) -> Vec<Slot> {
    g.pick(cast(card));
    let d = g.current();
    if d.prompt.purpose != Purpose::PlayPermission {
        return Vec::new();
    }
    (0..d.len())
        .map(|i| match d.candidates.option(Choice::at(i)) {
            Some(Opt::Object(slot)) => slot,
            other => panic!("only permanents are offered: {other:?}"),
        })
        .collect()
}

/// Of two permanents that both permit a cast and differ in what else they permit, the caster
/// chooses which is used, before the card leaves the library (see CR 601.3). Either may permit
/// more than the other, or each something the other doesn't.
#[test]
fn the_caster_chooses_between_permanents_that_permit_different_types() {
    for other in [RELIC.name, LANTERN.name] {
        for with_creature in [false, true] {
            let mut g = game();
            let creature = enters_exiling(&mut g, PERMIT.name, GOLEM.name);
            let second = enters_exiling(&mut g, PERMIT.name, other);
            lands(&mut g, 12);
            let relic = g.on_top(g.me, RELIC.name);
            assert_eq!(permitters(&mut g, relic), [creature, second]);
            assert_eq!(g.s.object(relic).zone(), In::Library);
            g.pick(Opt::Object(if with_creature { creature } else { second }));
            assert_eq!(g.s.object(relic).zone(), In::Stack);
            g.pass_both();
            let bear = g.on_top(g.me, BEAR.name);
            assert_eq!(g.offers_cast(bear), !with_creature);
            // The unused permission alone accepts it, so nothing is left to choose.
            let last = g.on_top(g.me, RELIC.name);
            assert_eq!(permitters(&mut g, last), []);
            assert_eq!(g.s.object(last).zone(), In::Stack);
            g.pass_both();
            let none = g.on_top(g.me, RELIC.name);
            assert!(!g.offers_cast(none), "both are used");
        }
    }
}

/// Nothing is asked where the permissions allow the same, or where only one accepts the spell.
#[test]
fn permanents_that_permit_the_same_types_ask_nothing() {
    for (other, spell) in [(GOLEM.name, RELIC.name), (RELIC.name, BEAR.name)] {
        let mut g = game();
        enters_exiling(&mut g, PERMIT.name, GOLEM.name);
        enters_exiling(&mut g, PERMIT.name, other);
        lands(&mut g, 8);
        let card = g.on_top(g.me, spell);
        assert_eq!(permitters(&mut g, card), []);
        assert_eq!(g.s.object(card).zone(), In::Stack);
    }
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
    castable_with(DISCOUNT.name, name, exiled, count)
}

/// [`castable`] with a `discounter` for each card of `exiled`.
fn castable_with(discounter: &str, name: &str, exiled: &[&str], count: usize) -> bool {
    let mut g = game();
    let discount = g.give(g.me, discounter, In::Hand);
    let (first, rest) = exiled.split_first().expect("a card to exile");
    let card = g.give(g.them, first, In::Graveyard);
    g.pick(cast(discount));
    g.pass_both();
    g.pass_both();
    assert_eq!(g.s.object(card).zone(), In::Exile);
    for more in rest {
        enters_exiling(&mut g, discounter, more);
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

/// A spell that shares two types with the exiled card costs {2} less, as one that shares one does.
#[test]
fn a_spell_that_shares_a_card_type_costs_two_less_once() {
    let castable = |name, exiled, count| castable_with(ANVIL.name, name, &[exiled], count);
    assert!(castable(GOLEM.name, GOLEM.name, 2), "two types");
    assert!(!castable(GOLEM.name, GOLEM.name, 1));
    assert!(castable(RELIC.name, GOLEM.name, 2), "one type");
    assert!(!castable(RELIC.name, GOLEM.name, 1));
    assert!(castable(RELIC.name, BEAR.name, 4), "no type");
    assert!(!castable(RELIC.name, BEAR.name, 3));
}

/// Each of two takes {2} off for its own card, and {1}{W} keeps its {W}.
#[test]
fn two_permanents_each_take_two_off_and_leave_colored_mana() {
    let castable = |name, exiled: &[&str], count| castable_with(ANVIL.name, name, exiled, count);
    assert!(castable(GOLEM.name, &[RELIC.name, BEAR.name], 0));
    assert!(castable(RELIC.name, &[RELIC.name, BEAR.name], 2));
    assert!(!castable(RELIC.name, &[RELIC.name, BEAR.name], 1));
    assert!(castable(BEAR.name, &[BEAR.name, BEAR.name], 1));
    assert!(!castable(BEAR.name, &[BEAR.name, BEAR.name], 0));
}

/// The rest of a filter is asked beside the shared type.
#[test]
fn a_spell_must_share_a_type_and_pass_the_rest_of_the_filter() {
    let castable = |name, exiled, count| castable_with(CREATURE_ANVIL.name, name, &[exiled], count);
    assert!(castable(GOLEM.name, RELIC.name, 2));
    assert!(!castable(GOLEM.name, PONDER.name, 3), "shares no type");
    assert!(!castable(RELIC.name, RELIC.name, 3), "no creature spell");
}

/// The cost paid is the one offered, also with more permanents than the cost cache holds.
#[test]
fn the_reduced_cost_is_the_one_paid() {
    for anvils in [1, 9] {
        let mut g = game();
        enters_exiling(&mut g, ANVIL.name, RELIC.name);
        for _ in 1..anvils {
            g.give(g.me, ANVIL.name, In::Battlefield);
        }
        lands(&mut g, 2);
        let relic = g.give(g.me, RELIC.name, In::Hand);
        g.pick(cast(relic));
        assert_eq!(g.s.object(relic).zone(), In::Stack);
        let second = g.give(g.me, RELIC.name, In::Hand);
        g.pass_both();
        assert!(!g.offers_cast(second), "both lands are tapped");
    }
}

/// With no card exiled nothing costs less. A permanent that left and came back is a new object,
/// which exiled nothing (see CR 400.7), and an opponent's spells never cost less.
#[test]
fn only_the_controllers_spells_cost_less_and_only_while_a_card_is_linked() {
    let mut g = game();
    lands(&mut g, 2);
    let relic = g.give(g.me, RELIC.name, In::Hand);
    let bare = g.give(g.me, ANVIL.name, In::Battlefield);
    assert!(!g.offers_cast(relic), "nothing was exiled");
    let anvil = enters_exiling(&mut g, ANVIL.name, RELIC.name);
    assert!(g.offers_cast(relic));
    assert_ne!(bare, anvil);

    let them = g.them;
    g.main(them);
    for _ in 0..2 {
        g.give(them, LAND.name, In::Battlefield);
    }
    let theirs = g.give(them, RELIC.name, In::Hand);
    assert!(!g.offers_cast(theirs));

    let me = g.me;
    g.main(me);
    assert!(g.offers_cast(relic));
    for zone in [In::Hand, In::Battlefield] {
        g.s.move_object(&mut Sink::off(), anvil, zone, Place::Top)
            .unwrap();
    }
    assert!(!g.offers_cast(relic), "a new object");
}
