//! Static abilities that work in one zone other than the battlefield ([CR 113.6b]): "An ability
//! that states which zones it functions in functions only from those zones." One works in a
//! graveyard and changes permanents, and one works on the stack and gives its own spell a
//! triggered ability.
//!
//! [CR 113.6b]: https://yawgatog.com/resources/magic-rules/#R1136b

use vellum_card::effect::build::{gain_life, you};
use vellum_card::{Comparison, ZoneSet};
use vellum_kernel::format::Format;
use vellum_kernel::static_ability::Unapplied;
use vellum_kernel::table::TableError;

use super::cast::{Game, cast};
use crate::facade::card::{
    Ability, Amount, CardDef, Condition, Face, Keywords, LayerSpec, Modification, Objects, Players,
    Trigger, Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Decklist, GameTable, Profile};

const YOUR_CREATURES: Objects = Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
};

/// "You control an artifact."
const WITH_AN_ARTIFACT: Condition = Condition::Compare(
    Amount::Count(&Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
    }),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

/// "As long as this card is in your graveyard and you control an artifact, creatures you control
/// have flying."
static SPIRIT: CardDef = CardDef {
    name: "Spirit",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: YOUR_CREATURES,
            condition: Some(WITH_AN_ARTIFACT),
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        })
        .in_graveyard()],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "Creatures you control lose all abilities."
static HUSH: CardDef = CardDef {
    name: "Hush",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: YOUR_CREATURES,
            condition: None,
            modifications: &[Modification::LoseAllAbilities],
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// "This spell has “When you cast this spell, you gain 3 life” as long as you control an
/// artifact."
static CALLER: CardDef = CardDef {
    name: "Caller",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(WITH_AN_ARTIFACT),
            modifications: &[Modification::grant(0)],
        })
        .on_the_stack()],
        grants: &[Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&gain_life(you(), 3))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static RELIC: CardDef = CardDef {
    name: "Relic",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[&SPIRIT, &HUSH, &CALLER, &RELIC]);
const DECK: &Decklist = &[(10, "Spirit"), (10, "Hush"), (10, "Caller"), (30, "Relic")];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn flies(g: &mut Game, slot: Slot) -> bool {
    let _ = g.current();
    g.s.derived(slot).keywords.contains(Keywords::FLYING)
}

fn move_to(g: &mut Game, slot: Slot, to: Zone) {
    (g.s.move_object(&mut Sink::off(), slot, to, Place::Top)).unwrap();
}

#[test]
fn it_works_in_its_owners_graveyard_alone_while_its_condition_holds() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let mine = g.give(me, "Caller", Zone::Battlefield);
    let theirs = g.give(them, "Caller", Zone::Battlefield);
    let relic = g.give(me, "Relic", Zone::Battlefield);
    g.give(them, "Relic", Zone::Battlefield);
    let spirit = g.give(me, "Spirit", Zone::Battlefield);
    assert!(!flies(&mut g, mine) && !flies(&mut g, spirit));

    // Each move into or out of the graveyard changes the layer results by itself.
    move_to(&mut g, spirit, Zone::Graveyard);
    assert!(flies(&mut g, mine));
    assert!(!flies(&mut g, theirs));
    move_to(&mut g, spirit, Zone::Exile);
    assert!(!flies(&mut g, mine));
    move_to(&mut g, spirit, Zone::Graveyard);
    assert!(flies(&mut g, mine));

    move_to(&mut g, relic, Zone::Hand);
    assert!(!flies(&mut g, mine));
}

#[test]
fn it_has_the_timestamp_of_its_cards_move_to_the_graveyard() {
    for hushed_last in [false, true] {
        let mut g = game();
        let me = g.me;
        let caller = g.give(me, "Caller", Zone::Battlefield);
        g.give(me, "Relic", Zone::Battlefield);
        let _ = g.current();
        if hushed_last {
            g.give(me, "Spirit", Zone::Graveyard);
            g.give(me, "Hush", Zone::Battlefield);
        } else {
            g.give(me, "Hush", Zone::Battlefield);
            g.give(me, "Spirit", Zone::Graveyard);
        }
        assert_eq!(flies(&mut g, caller), !hushed_last);
    }
}

#[test]
fn a_spell_triggers_with_what_it_gives_itself_only_under_the_condition() {
    for controls in [false, true] {
        let mut g = game();
        let me = g.me;
        if controls {
            g.give(me, "Relic", Zone::Battlefield);
        }
        let caller = g.give(me, "Caller", Zone::Hand);
        let life = g.s.player(me).life();
        g.pick(cast(caller));
        assert_eq!(g.s.stack().len(), if controls { 2 } else { 1 });
        // The condition is not read again as the ability resolves.
        for relic in crate::fixture_slots(g.s.permanents().slots()) {
            move_to(&mut g, relic, Zone::Exile);
        }
        while !g.s.stack().is_empty() {
            g.pass_both();
        }
        let gained = if controls { 3 } else { 0 };
        assert_eq!(g.s.player(me).life(), life + gained);
        // On the battlefield it has no such ability.
        assert_eq!(g.s.object(caller).zone(), Zone::Battlefield);
        assert!(g.s.grant_rows().is_empty());
    }
}

/// The table refuses what the layers cannot read for a card in a graveyard.
#[test]
fn the_table_refuses_one_about_its_own_card() {
    static OWN: CardDef = CardDef {
        name: "Own",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            types: Types::CREATURE,
            power: Some(2),
            toughness: Some(2),
            abilities: &[Ability::static_ability(&LayerSpec {
                affected: YOUR_CREATURES,
                condition: Some(Condition::EnteredThisTurn(Objects::This)),
                modifications: &[Modification::AddKeywords(Keywords::FLYING)],
            })
            .in_zones(ZoneSet::GRAVEYARD)],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };
    static OWN_CARDS: CardTable = CardTable::new(&[&OWN]);
    let deck: &Decklist = &[(60, "Own")];
    assert_eq!(
        GameTable::new(Format::CONSTRUCTED, &OWN_CARDS, [deck, deck]).unwrap_err(),
        TableError::Static {
            card: "Own",
            unapplied: Unapplied::OffBattlefield,
        }
    );
}

/// "As long as this card is in your graveyard, creatures you control have 'Creatures you control
/// have flying.'": a static ability it gives would apply only from the layers' next run, so the
/// table refuses it, as it refuses an emblem that gives one.
#[test]
fn the_table_refuses_one_that_gives_a_static_ability() {
    static GIVES: CardDef = CardDef {
        name: "Gives",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face {
            types: Types::CREATURE,
            power: Some(2),
            toughness: Some(2),
            abilities: &[Ability::static_ability(&LayerSpec {
                affected: YOUR_CREATURES,
                condition: None,
                modifications: &[Modification::grant(0)],
            })
            .in_graveyard()],
            grants: &[Ability::static_ability(&LayerSpec {
                affected: YOUR_CREATURES,
                condition: None,
                modifications: &[Modification::AddKeywords(Keywords::FLYING)],
            })],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
        tokens: &[],
    };
    static GIVES_CARDS: CardTable = CardTable::new(&[&GIVES]);
    let deck: &Decklist = &[(60, "Gives")];
    assert_eq!(
        GameTable::new(Format::CONSTRUCTED, &GIVES_CARDS, [deck, deck]).unwrap_err(),
        TableError::Static {
            card: "Gives",
            unapplied: Unapplied::OffBattlefield,
        }
    );
}
