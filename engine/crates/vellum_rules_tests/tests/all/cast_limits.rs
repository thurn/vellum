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
    Opt::cast(slot, FaceIx::FRONT, Castings::NONE)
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

/// Seventeen unused "play one of those cards" groups in one turn continue in `Large`, and casting
/// from one group ends only that group's other permissions.
#[test]
fn seventeen_unused_groups_continue_in_large() {
    use crate::facade::ids::LargeSlot;
    use crate::facade::{Decision, Large, Replay, Scratch, State, Step, apply, next};

    static PAIR: CardDef = card(
        "Test Pair Beacon",
        &[Face::EMPTY
            .types(Types::ENCHANTMENT)
            .abilities(&[Ability::activated(Cost::NONE).effect(&sequence(&[
                exile(top_of_library(&you(), 2)),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfYourNextTurn,
                    CastTerms::PLAIN.spells(&instant_or_sorcery()).once(),
                ),
            ]))])],
    );
    static MANY_CARDS: CardTable = CardTable::new(&[&PAIR, &RED, &BLUE]);
    const BIG_DECK: &Decklist = &[(1, PAIR.name), (30, RED.name), (30, BLUE.name)];

    let mut g = Game::with(&MANY_CARDS, BIG_DECK, Profile::EXACT);
    let me = g.me;
    let beacon: LargeSlot = g.give(me, PAIR.name, Zone::Battlefield).into();
    // Alternate two differently named instants on top so every pair has two distinct offers.
    for _ in 0..17 {
        g.on_top(me, RED.name);
        g.on_top(me, BLUE.name);
    }
    let t = g.t;
    let mut s: State<Large> = g.s.widen();
    let mut x = Scratch::<Large>::new();

    let decide = |s: &mut State<Large>, x: &mut Scratch<Large>| -> Decision<Large> {
        let Step::Decide(d) = next(s, &t, x, &mut Replay) else {
            panic!("expected a decision");
        };
        d
    };
    let find_opt = |d: &Decision<Large>, opt: Opt<Large>| {
        (0..d.len())
            .map(crate::facade::Choice::at)
            .find(|&c| d.candidates.option(c) == Some(opt))
    };
    let pick = |s: &mut State<Large>, x: &mut Scratch<Large>, opt: Opt<Large>| {
        let d = decide(s, x);
        let c = find_opt(&d, opt).unwrap_or_else(|| panic!("{opt:?} not offered in {d:?}"));
        apply(s, &t, x, &mut Replay, c);
    };
    let resolve = |s: &mut State<Large>, x: &mut Scratch<Large>| {
        loop {
            let d = decide(s, x);
            if s.stack().is_empty() {
                break;
            }
            let c = find_opt(&d, Opt::Pass).unwrap();
            apply(s, &t, x, &mut Replay, c);
        }
    };
    let cast_opt = |slot: LargeSlot| Opt::<Large>::cast(slot, FaceIx::FRONT, Castings::NONE);
    let is_offered = |s: &mut State<Large>, x: &mut Scratch<Large>, slot: LargeSlot| {
        find_opt(&decide(s, x), cast_opt(slot)).is_some()
    };

    // Give 17 unused groups of two permissions each in one turn.
    let mut groups: Vec<[LargeSlot; 2]> = Vec::with_capacity(17);
    let exile_key = crate::facade::state::ZoneKey::Of(me, Zone::Exile);
    for _ in 0..17 {
        let before = s.zone(exile_key);
        let activate = Opt::Activate {
            slot: beacon,
            ability: ObjectAbility::own(0),
        };
        pick(&mut s, &mut x, activate);
        resolve(&mut s, &mut x);
        let exiled: Vec<LargeSlot> = s
            .cast_permissions()
            .map(|p| p.card.slot)
            .filter(|&slot| !before.contains(slot))
            .collect();
        assert_eq!(exiled.len(), 2);
        groups.push([exiled[0], exiled[1]]);
    }

    assert_eq!(s.cast_permissions().count(), 34);
    for &[a, b] in &groups {
        assert!(is_offered(&mut s, &mut x, a) && is_offered(&mut s, &mut x, b));
    }

    // Using the 17th group (index 16) ends only its partner and leaves the other 16 groups alone.
    let [used, partner] = groups[16];
    pick(&mut s, &mut x, cast_opt(used));
    resolve(&mut s, &mut x);
    assert!(!is_offered(&mut s, &mut x, partner));
    for &[a, b] in &groups[..16] {
        assert!(is_offered(&mut s, &mut x, a) && is_offered(&mut s, &mut x, b));
    }

    // Using the 1st group (index 0) leaves groups 1..16 alone.
    let [first_used, first_partner] = groups[0];
    pick(&mut s, &mut x, cast_opt(first_used));
    resolve(&mut s, &mut x);
    assert!(!is_offered(&mut s, &mut x, first_partner));
    for &[a, b] in &groups[1..16] {
        assert!(is_offered(&mut s, &mut x, a) && is_offered(&mut s, &mut x, b));
    }
}
