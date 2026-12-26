//! "{T}, Pay 1 life: Add one mana of any color." granted to lands: the mana solver plans it as it
//! does a permanent's own ([CR 119.4]): "If a cost or effect allows a player to pay an amount of
//! life greater than 0, the player may do so only if their life total is greater than or equal to
//! the amount of the payment."
//!
//! [CR 119.4]: https://yawgatog.com/resources/magic-rules/#R1194

use super::LAND;
use super::cast::{Game, ISLAND, cast};
use crate::facade::bitboard::Bitboard;
use crate::facade::mana::{self, Paying};
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::table::TableError;
use crate::facade::{CardTable, Choice, Decklist, GameTable, Opt, Payment, Profile, reference};
use vellum_card::prelude::{creature_you_control, permanents};
use vellum_card::{
    Ability, CardDef, Cost, CostPart, Face, Filter, LayerSpec, ManaColor, ManaSet, Modification,
    ObjectAbility, Objects, Players, Purpose, Subtype, Subtypes, TargetSpec, Types, mana as cost,
};
use vellum_kernel::format::Format;

/// "{T}, Pay 1 life: Add one mana of any color."
static LIFE_MANA: [Ability; 1] = [Ability::mana(
    Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]),
    ManaSet::any_color(1),
)];

/// "{T}: Add {C}." and "Other Caves you control have '{T}, Pay 1 life: Add one mana of any
/// color.'"
static SHRINE: CardDef = vellum_card::definition::card(
    "Test Shrine",
    &[Face::EMPTY
        .types(Types::LAND)
        .subtypes(Subtypes::of(&[Subtype::Cave]))
        .abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
            Ability::static_ability(&LayerSpec {
                affected: Objects::Other(&permanents(Filter::All(&[
                    Filter::Whose(&Players::You),
                    Filter::Subtype(Subtype::Cave),
                ]))),
                condition: None,
                modifications: &[Modification::grant(0)],
            }),
        ])
        .grants(&LIFE_MANA)],
);
/// A Cave with "{T}: Add {C}." and "{1}, {T}: Add one mana of any color."
static CAVERN: CardDef = vellum_card::definition::card(
    "Test Cavern",
    &[Face::EMPTY
        .types(Types::LAND)
        .subtypes(Subtypes::of(&[Subtype::Cave]))
        .abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
            Ability::mana(
                Cost::of(cost("{1}"), &[CostPart::TAP]),
                ManaSet::any_color(1),
            ),
        ])],
);
/// A Cave with no ability of its own.
static HOLLOW: CardDef = vellum_card::definition::card(
    "Test Hollow",
    &[Face::EMPTY
        .types(Types::LAND)
        .subtypes(Subtypes::of(&[Subtype::Cave]))],
);
/// {U}{R}
static BLUE_RED: CardDef = vellum_card::definition::card(
    "Test Blue Red",
    &[Face::EMPTY.types(Types::SORCERY).cost(cost("{U}{R}"))],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &ISLAND, &SHRINE, &CAVERN, &HOLLOW, &BLUE_RED]);

const DECK: &Decklist = &[
    (20, "Test Land"),
    (8, "Test Island"),
    (4, "Test Shrine"),
    (4, "Test Cavern"),
    (4, "Test Hollow"),
    (4, "Test Blue Red"),
];

fn game(payment: Payment) -> Game {
    let profile = Profile {
        payment,
        ..Profile::EXACT
    };
    Game::with(&CARDS, DECK, profile)
}

/// Every small board of these lands, at life totals that bind and one that does not: the solver
/// and the reference payer, which plays every sequence of mana abilities, agree on whether each
/// cost is payable, and each plan leaves no life total below 0.
#[test]
fn every_small_board_agrees_with_the_reference() {
    let costs = [
        "{1}",
        "{3}",
        "{R}",
        "{C}{R}",
        "{U}{R}",
        "{1}{B}",
        "{B}{B}{B}",
    ];
    let (mut compared, mut paid) = (0, 0);
    for board in 0..3 * 3 * 3 * 2 {
        let mut g = game(Payment::KeepMostPayable);
        for (name, n) in [
            (SHRINE.name, board % 3),
            (CAVERN.name, board / 3 % 3),
            (HOLLOW.name, board / 9 % 3),
            (ISLAND.name, board / 27),
        ] {
            for _ in 0..n {
                g.give(g.me, name, Zone::Battlefield);
            }
        }
        g.current();
        for life in [0, 1, 2, 20] {
            g.s.board().set_life(g.me, life);
            for price in costs.map(cost) {
                let nothing = Paying::NOTHING;
                let none = Bitboard::EMPTY;
                let mut off = Sink::off();
                let plans =
                    mana::plans(&g.s, &g.t, &mut off, g.me, price, none, false, nothing).unwrap();
                let Some(expected) = reference::reference_sequences(&g.s, &g.t, g.me, price) else {
                    continue;
                };
                compared += 1;
                assert_eq!(
                    !plans.is_empty(),
                    expected,
                    "board {board}, {life} life, {price:?}"
                );
                for i in 0..plans.len() {
                    let mut after = g.s;
                    let plan = plans.get(i).unwrap();
                    mana::pay(&mut after, &g.t, &mut off, g.me, price, none, plan, nothing)
                        .unwrap();
                    assert!(after.player(g.me).life() >= 0);
                    paid += 1;
                }
            }
        }
    }
    assert!(compared > 1000 && paid > 500, "{compared}, {paid}");
}

/// The Island makes the {U}, so only the {R} takes life.
#[test]
fn a_payment_spends_life_last() {
    let mut g = game(Payment::KeepMostPayable);
    for name in [SHRINE.name, HOLLOW.name, HOLLOW.name, ISLAND.name] {
        g.give(g.me, name, Zone::Battlefield);
    }
    let spell = g.give(g.me, BLUE_RED.name, Zone::Hand);
    let life = g.s.player(g.me).life();
    g.pick(cast(spell));
    while g.current().prompt.purpose == Purpose::Mana {
        g.choose(Choice(0));
    }
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    assert_eq!(g.s.player(g.me).life(), life - 1);
}

#[test]
fn it_is_offered_at_priority_and_takes_the_life() {
    let mut g = game(Payment::Manual);
    g.give(g.me, SHRINE.name, Zone::Battlefield);
    let hollow = g.give(g.me, HOLLOW.name, Zone::Battlefield);
    // A land to play keeps the player's priority.
    g.give(g.me, LAND.name, Zone::Hand);
    let life = g.s.player(g.me).life();
    g.current();
    g.pick(Opt::Activate {
        slot: hollow,
        ability: ObjectAbility::Granted(0),
    });
    g.pick(Opt::Number(ManaColor::Green.index() as u8));
    assert_eq!(g.s.player(g.me).life(), life - 1);
    assert_eq!(g.s.player(g.me).mana()[ManaColor::Green], 1);
    assert!(g.s.object(hollow).is_tapped());
}

/// A creature might sacrifice itself for mana after it was tapped for this ability, which the
/// solver's planned sequences would miss, so a card that grants it to creatures is refused.
#[test]
fn a_table_refuses_the_ability_granted_to_creatures() {
    static RITE: CardDef = vellum_card::definition::card(
        "Test Rite",
        &[Face::EMPTY
            .types(Types::ENCHANTMENT)
            .abilities(&[Ability::static_ability(&LayerSpec {
                affected: permanents(creature_you_control()),
                condition: None,
                modifications: &[Modification::grant(0)],
            })])
            .grants(&LIFE_MANA)],
    );
    static REFUSED: CardTable = CardTable::new(&[&RITE]);
    let deck: &Decklist = &[(1, "Test Rite")];
    assert_eq!(
        GameTable::new(Format::CONSTRUCTED, &REFUSED, [deck, deck]).err(),
        Some(TableError::Granted { card: "Test Rite" })
    );
}

/// "Enchanted land has '{T}, Pay 1 life: Add one mana of any color.'" gives the ability to lands
/// alone, so a table accepts it. "Enchanted creature has ..." is refused, as a grant to creatures
/// is.
#[test]
fn a_table_reads_the_ability_an_aura_gives_only_to_a_land() {
    const ENCHANTED_HAS: Ability = Ability::static_ability(&LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications: &[Modification::grant(0)],
    });
    static OF_A_LAND: CardDef = vellum_card::definition::card(
        "Test Land Aura",
        &[Face::EMPTY
            .types(Types::ENCHANTMENT)
            .subtypes(Subtypes::of(&[Subtype::Aura]))
            .abilities(&[
                Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
                ENCHANTED_HAS,
            ])
            .grants(&LIFE_MANA)],
    );
    static OF_A_CREATURE: CardDef = vellum_card::definition::card(
        "Test Creature Aura",
        &[Face::EMPTY
            .types(Types::ENCHANTMENT)
            .subtypes(Subtypes::of(&[Subtype::Aura]))
            .abilities(&[
                Ability::spell().target(&TargetSpec::creature()),
                ENCHANTED_HAS,
            ])
            .grants(&LIFE_MANA)],
    );
    static AURAS: CardTable = CardTable::new(&[&OF_A_LAND, &OF_A_CREATURE]);
    let refused = |name| {
        let deck: &Decklist = &[(1, name)];
        GameTable::new(Format::CONSTRUCTED, &AURAS, [deck, deck]).err()
    };
    assert_eq!(refused("Test Land Aura"), None);
    assert_eq!(
        refused("Test Creature Aura"),
        Some(TableError::Granted {
            card: "Test Creature Aura"
        })
    );
}
