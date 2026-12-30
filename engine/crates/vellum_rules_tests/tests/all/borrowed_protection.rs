//! "As long as a card exiled with [this] has protection, equipped creature has protection."
//! ([`Modification::BorrowProtection`]): the creature has protection from the same qualities as the
//! cards ([CR 702.16a]), and "hexproof from [quality]" as the cards have it.
//!
//! [CR 702.16a]: https://yawgatog.com/resources/magic-rules/#R70216a

use vellum_card::ObjectAbility;
use vellum_card::Protection;
use vellum_card::prelude::*;

use super::LAND;
use super::cast::{BEAR, Game};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::{CardTable, Decklist, Opt, Profile};

const EXILED: LentFrom = LentFrom::ExiledWithThis(Filter::Any);

static BLADE: CardDef = card(
    "Test Blade",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::BorrowKeywords {
                    keywords: Keywords::FLYING.union(Keywords::HEXPROOF_FAMILY),
                    from: &EXILED,
                },
                Modification::BorrowProtection(&EXILED),
            ],
        }),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&exile_linked(target())),
    ])],
);

/// "Protection from red" and "protection from multicolored", each of the creature itself.
static FROM_RED: LayerSpec = LayerSpec {
    affected: Objects::This,
    condition: None,
    modifications: &[Modification::AddProtection(Protection::Colors(Colors::RED))],
};
static FROM_MULTICOLORED: LayerSpec = LayerSpec {
    affected: Objects::This,
    condition: None,
    modifications: &[Modification::AddProtection(Protection::MULTICOLORED)],
};

static RED_KNIGHT: CardDef = card(
    "Test Red Ward",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .keywords(Keywords::HEXPROOF_FROM_BLACK)
        .abilities(&[Ability::static_ability(&FROM_RED)])],
);

static SERPENT: CardDef = card(
    "Test Serpent",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[Ability::static_ability(&FROM_MULTICOLORED)])],
);

/// "Creatures lose all abilities."
static HUSH: CardDef = card(
    "Test Hush",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Types(Types::CREATURE)),
            condition: None,
            modifications: &[Modification::LoseAllAbilities],
        })])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &BLADE, &RED_KNIGHT, &SERPENT, &HUSH]);

const DECK: &Decklist = &[
    (20, "Test Land"),
    (8, "Test Bear"),
    (2, "Test Blade"),
    (2, "Test Red Ward"),
    (2, "Test Serpent"),
    (2, "Test Hush"),
];

fn refresh(g: &mut Game) {
    vellum_rules::continuous::layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();
}

/// Exiles the card named `name` with `blade`.
fn exile(g: &mut Game, blade: Slot, name: &str) {
    let me = g.me;
    g.give(me, name, Zone::Graveyard);
    g.s.board().set_tapped(blade, false);
    g.pick(Opt::Activate {
        slot: blade,
        ability: ObjectAbility::own(1),
    });
    g.pass_both();
    refresh(g);
}

#[test]
fn the_equipped_creature_has_each_protection_of_the_exiled_cards() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let blade = g.give(me, "Test Blade", Zone::Battlefield);
    let other_blade = g.give(me, "Test Blade", Zone::Battlefield);
    let bear = g.give(me, "Test Bear", Zone::Battlefield);
    let other = g.give(me, "Test Bear", Zone::Battlefield);
    g.s.board().attach(blade, bear);
    g.s.board().attach(other_blade, other);
    let colors = |g: &Game, slot| g.s.protection(g.s.permanent_at(slot).unwrap()).colors();
    let rows = |g: &Game, slot| -> Vec<Protection> {
        g.s.protection_rows(&g.t, slot)
            .map(|row| row.from)
            .collect()
    };
    refresh(&mut g);
    assert_eq!(colors(&g, bear), Colors::NONE);

    exile(&mut g, blade, "Test Red Ward");
    assert_eq!(colors(&g, bear), Colors::RED);
    let keywords = g.s.keywords(&g.t, bear);
    assert!(keywords.0 & Keywords::HEXPROOF_FROM_BLACK.0 != 0);
    assert_eq!(keywords.0 & Keywords::HEXPROOF.0, 0);
    assert!(rows(&g, bear).is_empty());

    exile(&mut g, blade, "Test Serpent");
    assert_eq!(colors(&g, bear), Colors::RED);
    assert_eq!(rows(&g, bear), [Protection::MULTICOLORED]);
    assert_eq!(
        g.s.protection_rows(&g.t, bear).next().unwrap().giver,
        Some(bear)
    );
    g.s.check_invariants(&g.t).unwrap();

    // The other Equipment exiled nothing, and the first gives nothing once it leaves the creature.
    assert_eq!(colors(&g, other), Colors::NONE);
    assert!(rows(&g, other).is_empty());
    g.s.board().attach(blade, other);
    refresh(&mut g);
    assert_eq!(colors(&g, bear), Colors::NONE);
    assert!(rows(&g, bear).is_empty());
    assert_eq!(rows(&g, other), [Protection::MULTICOLORED]);
}

/// An effect that removes abilities shares layer 6 with the borrowing, so the layers ask whether one
/// depends on the other (see CR 613.8). Neither does: the later of the two in timestamp order wins.
#[test]
fn an_effect_that_removes_abilities_applies_in_timestamp_order() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let blade = g.give(me, "Test Blade", Zone::Battlefield);
    let bear = g.give(me, "Test Bear", Zone::Battlefield);
    g.s.board().attach(blade, bear);
    exile(&mut g, blade, "Test Red Ward");
    exile(&mut g, blade, "Test Serpent");
    assert!(g.s.protection_rows(&g.t, bear).next().is_some());

    g.give(me, "Test Hush", Zone::Battlefield);
    refresh(&mut g);
    let protection = g.s.protection(g.s.permanent_at(bear).unwrap());
    assert_eq!(protection.colors(), Colors::NONE);
    assert!(g.s.protection_rows(&g.t, bear).next().is_none());
    g.s.check_invariants(&g.t).unwrap();
}

/// "As long as an exiled creature card with a blood counter on it has protection, this has
/// protection", from the same quality, whoever owns the card.
#[test]
fn protection_is_borrowed_from_marked_cards_in_any_exile() {
    const BLOOD: LentFrom =
        LentFrom::Exile(Filter::All(&[creature(), with_counter(CounterKind::Blood)]));
    static FALLEN: CardDef = card(
        "Test Fallen",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .power_toughness(5, 4)
            .abilities(&[Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: None,
                modifications: &[Modification::BorrowProtection(&BLOOD)],
            })])],
    );
    static TABLE: CardTable = CardTable::new(&[&LAND, &FALLEN, &RED_KNIGHT, &SERPENT]);
    const LIST: &Decklist = &[
        (30, LAND.name),
        (2, FALLEN.name),
        (2, RED_KNIGHT.name),
        (2, SERPENT.name),
    ];

    let mut g = Game::with(&TABLE, LIST, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let fallen = g.give(me, FALLEN.name, Zone::Battlefield);
    let knight = g.give(them, RED_KNIGHT.name, Zone::Exile);
    let serpent = g.give(me, SERPENT.name, Zone::Exile);
    let mark = |g: &mut Game, slot| {
        let at = g.s.current(g.s.object_ref(slot)).unwrap();
        g.s.add_counters(at, CounterKind::Blood, 1, false).unwrap();
        refresh(g);
    };
    let colors = |g: &Game| g.s.protection(g.s.permanent_at(fallen).unwrap()).colors();
    refresh(&mut g);
    assert_eq!(colors(&g), Colors::NONE);
    mark(&mut g, knight);
    assert_eq!(colors(&g), Colors::RED);
    assert!(g.s.protection_rows(&g.t, fallen).next().is_none());
    mark(&mut g, serpent);
    let rows: Vec<_> = (g.s.protection_rows(&g.t, fallen))
        .map(|row| row.from)
        .collect();
    assert_eq!(rows, [Protection::MULTICOLORED]);
    g.s.check_invariants(&g.t).unwrap();
}
