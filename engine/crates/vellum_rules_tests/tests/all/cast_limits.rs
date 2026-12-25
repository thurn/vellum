//! Permissions that allow one spell between them (`CastTerms::once`), as "you may cast an instant or
//! sorcery spell from among those exiled cards", with test-only cards.

use vellum_card::ObjectAbility;
use vellum_card::effect::build::{exile, permit_cast, sequence, those, top_of_library, you};
use vellum_card::prelude::{
    Ability, CardDef, CastTerms, Castings, Cost, Duration, Face, FaceIx, Types, card,
    instant_or_sorcery, mana,
};

use super::LAND;
use super::cast::{Game, index_of};
use crate::facade::ids::Slot;
use crate::facade::state::{Continuous, Permission, Zone};
use crate::facade::{CardTable, Decklist, Opt, Profile};

/// "{0}: Exile the top three cards of your library. Until the end of your next turn, you may cast
/// an instant or sorcery spell from among those exiled cards."
static BEACON: CardDef = card(
    "Test Beacon",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&sequence(&[
            exile(top_of_library(&you(), 3)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.spells(&instant_or_sorcery()).once(),
            ),
        ]))])],
);

/// The same for up to two spells.
static TWICE: CardDef = card(
    "Test Second Beacon",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&sequence(&[
            exile(top_of_library(&you(), 3)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms {
                    max_casts: Some(2),
                    ..CastTerms::PLAIN
                },
            ),
        ]))])],
);

const SPARK: Face = Face::EMPTY
    .cost(mana("{0}"))
    .types(Types::INSTANT)
    .abilities(&[Ability::spell()]);

/// Three {0} instants that do nothing. A question offers equal cards once, so each has a name.
static RED: CardDef = card("Test Red Spark", &[SPARK]);
static BLUE: CardDef = card("Test Blue Spark", &[SPARK]);
static GREEN: CardDef = card("Test Green Spark", &[SPARK]);
const SPARKS: [&str; 3] = [RED.name, BLUE.name, GREEN.name];

/// A {0} creature.
static BEAR: CardDef = card(
    "Test Bear",
    &[Face::EMPTY
        .cost(mana("{0}"))
        .types(Types::CREATURE)
        .power_toughness(2, 2)],
);

static CARDS: CardTable = CardTable::new(&[&BEACON, &TWICE, &RED, &BLUE, &GREEN, &BEAR, &LAND]);

const DECK: &Decklist = &[
    (2, BEACON.name),
    (2, TWICE.name),
    (4, RED.name),
    (4, BLUE.name),
    (4, GREEN.name),
    (4, BEAR.name),
    (20, LAND.name),
];

fn cast(slot: Slot) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::NONE,
    }
}

fn offered(g: &mut Game, slot: Slot) -> bool {
    index_of(&g.current(), cast(slot)).is_some()
}

/// Puts `names` on top of the library and resolves the ability of `source`, which exiles them.
fn exiles(g: &mut Game, source: Slot, names: [&str; 3]) -> [Slot; 3] {
    let cards = names.map(|name| g.on_top(g.me, name));
    g.pick(Opt::Activate {
        slot: source,
        ability: ObjectAbility::own(0),
    });
    g.pass_both();
    for card in cards {
        assert_eq!(g.s.object(card).zone(), Zone::Exile);
    }
    cards
}

/// Casting one spell from among the cards ends the permission for the others, and a creature card
/// among them never had one that could be used.
#[test]
fn one_spell_uses_up_the_permission_for_all_the_cards() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let beacon = g.give(g.me, BEACON.name, Zone::Battlefield);
    let [first, second, bear] = exiles(&mut g, beacon, [RED.name, BLUE.name, BEAR.name]);
    assert!(offered(&mut g, first) && offered(&mut g, second));
    assert!(!offered(&mut g, bear));
    g.pick(cast(first));
    // The spell is still on the stack: it was cast, whatever becomes of it.
    assert!(!offered(&mut g, second));
    g.pass_both();
    assert!(!offered(&mut g, second));
    assert_eq!(g.s.object(second).zone(), Zone::Exile);
    assert_eq!(g.s.cast_permissions().count(), 0);
}

/// Each activation allows a spell of its own, from among the cards it exiled.
#[test]
fn two_activations_allow_a_spell_each() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let beacon = g.give(g.me, BEACON.name, Zone::Battlefield);
    let one = exiles(&mut g, beacon, SPARKS);
    let two = exiles(&mut g, beacon, SPARKS);
    g.pick(cast(two[0]));
    g.pass_both();
    assert!(!offered(&mut g, two[1]) && !offered(&mut g, two[2]));
    assert!(offered(&mut g, one[0]));
    g.pick(cast(one[0]));
    g.pass_both();
    assert!(!offered(&mut g, one[1]) && !offered(&mut g, one[2]));
}

/// A card that may also be cast under a permission with no limit is cast under that one, and the
/// limited permission is left for another card.
#[test]
fn a_permission_with_no_limit_is_used_first() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let beacon = g.give(g.me, BEACON.name, Zone::Battlefield);
    let [first, second, _] = exiles(&mut g, beacon, SPARKS);
    let source = g.s.definition(beacon).record(&g.t).0;
    let also = Continuous::Cast(g.s.object_ref(first), Permission::new(g.me));
    g.s.start_effect(source, also, crate::facade::state::Duration::EndOfTurn)
        .unwrap();
    g.pick(cast(first));
    g.pass_both();
    assert!(offered(&mut g, second));
}

/// A limit of two counts down.
#[test]
fn a_limit_of_two_allows_two_spells() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let beacon = g.give(g.me, TWICE.name, Zone::Battlefield);
    let cards = exiles(&mut g, beacon, SPARKS);
    for (casts, &card) in cards[..2].iter().enumerate() {
        let left = g.s.cast_permissions().filter_map(|p| p.terms.limit());
        assert!(
            left.map(|limit| usize::from(limit.left()))
                .all(|n| n == 2 - casts)
        );
        g.pick(cast(card));
        g.pass_both();
    }
    assert!(!offered(&mut g, cards[2]));
}
