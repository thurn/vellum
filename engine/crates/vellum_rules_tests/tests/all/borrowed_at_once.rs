//! "Creatures you control gain flying until end of turn if a creature you control has flying. The
//! same is true for ... landwalk, protection ..." ([`Modification::BorrowKeywords`] and
//! [`Modification::BorrowProtection`] of a resolving effect), with test-only cards: what the
//! creatures have as it resolves is locked in ([CR 611.2c], [CR 608.2h]), each landwalk and
//! each protection apart.
//!
//! [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h

use vellum_card::phrases::blocked_by;
use vellum_card::prelude::*;
use vellum_card::{BlockedBy, ObjectAbility, Protection, SparedAuras, Stat};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::memos::Memo;

use super::LAND;
use super::cast::{BEAR, Game};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Decklist, Opt, Profile};

const YOURS: Filter = Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]);
const LENT: LentFrom = LentFrom::Battlefield(YOURS);

/// "{T}: Creatures you control gain flying until end of turn if a creature you control has flying.
/// The same is true for landwalk and protection."
static BANNER: CardDef = card(
    "Test Banner",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::TAP).effect(&modify(
            permanents(YOURS),
            &[
                Modification::BorrowKeywords {
                    keywords: Keywords::FLYING.union(Keywords::ANY_LANDWALK),
                    from: &LENT,
                },
                Modification::BorrowProtection(&LENT),
            ],
            Duration::EndOfTurn,
        ))])],
);

const NONBASIC: Filter = Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
]);
const NOT_THE_NUMBER: Filter = Filter::Not(&Filter::ChosenNumberIs(&[Stat::ManaValue]));

const fn has(from: Protection) -> Modification {
    Modification::AddProtection(from)
}

/// Flying, trample, islandwalk, nonbasic landwalk and protection from red and from multicolored.
static CHAMPION: CardDef = card(
    "Test Champion",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .keywords(
            Keywords::FLYING
                .union(Keywords::TRAMPLE)
                .union(Keywords::ISLANDWALK),
        )
        .abilities(&[
            Ability::rule_change(
                &const { blocked_by(Objects::This, BlockedBy::DefendingPlayerControls(&NONBASIC)) },
            ),
            Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: None,
                modifications: &[
                    has(Protection::Colors(Colors::RED)),
                    has(Protection::MULTICOLORED),
                ],
            }),
        ])],
);

/// Protection from each mana value other than the number it chose.
static ORACLE: CardDef = card(
    "Test Oracle",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[
            Ability::replacing(&Replacement::choose_random_number_as_enters(2, 4)),
            Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: None,
                modifications: &[has(Protection::From(&NOT_THE_NUMBER))],
            }),
        ])],
);

/// "Creatures you control have protection from blue. This effect doesn't remove Auras."
static WARD: CardDef = card(
    "Test Ward",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(YOURS),
            condition: None,
            modifications: &[has(Protection::Sparing(
                &Protection::Colors(Colors::BLUE),
                SparedAuras::All,
            ))],
        })])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &BANNER, &CHAMPION, &ORACLE, &WARD]);

const DECK: &Decklist = &[
    (20, "Test Land"),
    (8, "Test Bear"),
    (2, "Test Banner"),
    (2, "Test Champion"),
    (2, "Test Oracle"),
    (2, "Test Ward"),
];

fn refresh(g: &mut Game) {
    vellum_rules::continuous::layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();
}

fn rally(g: &mut Game) {
    let banner = g.give(g.me, "Test Banner", Zone::Battlefield);
    refresh(g);
    g.pick(Opt::Activate {
        slot: banner,
        ability: ObjectAbility::own(0),
    });
    g.pass_both();
    refresh(g);
    g.s.check_invariants(&g.t).unwrap();
}

fn colors(g: &Game, slot: Slot) -> Colors {
    g.s.protection(g.s.permanent_at(slot).unwrap()).colors()
}

fn landwalk_rules(g: &Game, slot: Slot) -> usize {
    g.s.effect_rule_ids_on(g.s.object_ref(slot)).count()
}

#[test]
fn creatures_keep_what_one_of_them_had_as_the_effect_began() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let bear = g.give(me, "Test Bear", Zone::Battlefield);
    let champion = g.give(me, "Test Champion", Zone::Battlefield);
    let twin = g.give(me, "Test Champion", Zone::Battlefield);
    let theirs = g.give(g.them, "Test Bear", Zone::Battlefield);
    rally(&mut g);
    // What had it leaves, and one that arrives later was not there to be affected.
    g.s.move_object(&mut Sink::off(), champion, Zone::Graveyard, Place::Top)
        .unwrap();
    g.s.move_object(&mut Sink::off(), twin, Zone::Graveyard, Place::Top)
        .unwrap();
    let late = g.give(me, "Test Bear", Zone::Battlefield);
    refresh(&mut g);

    let gained = Keywords::FLYING.union(Keywords::ISLANDWALK);
    assert_eq!(
        g.s.keywords(&g.t, bear),
        gained,
        "no trample, which it doesn't name"
    );
    assert_eq!(
        landwalk_rules(&g, bear),
        1,
        "the nonbasic landwalk of both, once"
    );
    assert_eq!(colors(&g, bear), Colors::RED);
    let rows: Vec<_> = (g.s.protection_rows(&g.t, bear))
        .map(|row| row.from)
        .collect();
    assert_eq!(rows, [Protection::MULTICOLORED]);
    for other in [theirs, late] {
        assert_eq!(g.s.keywords(&g.t, other), Keywords::NONE);
        assert_eq!(landwalk_rules(&g, other), 0);
        assert_eq!(colors(&g, other), Colors::NONE);
    }
}

#[test]
fn a_protection_from_what_was_chosen_is_lent_with_the_choice() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let bear = g.give(me, "Test Bear", Zone::Battlefield);
    let oracle = g.give(me, "Test Oracle", Zone::Battlefield);
    g.s.board()
        .remember(oracle, Memo::Chosen(ChosenValue::Number(3)))
        .unwrap();
    rally(&mut g);
    g.s.move_object(&mut Sink::off(), oracle, Zone::Graveyard, Place::Top)
        .unwrap();
    refresh(&mut g);
    let row = g.s.protection_rows(&g.t, bear).next().unwrap();
    assert_eq!(row.from, Protection::From(&NOT_THE_NUMBER));
    assert_eq!(row.chosen, Some(ChosenValue::Number(3)));
}

/// The Auras an effect spares are no part of the protection it gives, so what is lent is the plain
/// protection.
#[test]
fn a_protection_that_spares_auras_is_lent_without_sparing_them() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let bear = g.give(me, "Test Bear", Zone::Battlefield);
    let ward = g.give(me, "Test Ward", Zone::Battlefield);
    refresh(&mut g);
    assert_eq!(
        colors(&g, bear),
        Colors::NONE,
        "a row of the table of grants says it"
    );
    rally(&mut g);
    g.s.move_object(&mut Sink::off(), ward, Zone::Graveyard, Place::Top)
        .unwrap();
    refresh(&mut g);
    assert_eq!(colors(&g, bear), Colors::BLUE);
    assert!(g.s.protection_rows(&g.t, bear).next().is_none());
}

#[test]
fn nothing_is_gained_where_no_creature_has_any() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let bear = g.give(g.me, "Test Bear", Zone::Battlefield);
    rally(&mut g);
    assert_eq!(g.s.keywords(&g.t, bear), Keywords::NONE);
    assert_eq!(g.s.effects().len(), 0);
}
