//! A copy exception that applies only if the copy isn't a creature, on copiable values that
//! carry it already. The values run past what a `Small` game holds, so these are `Large`.

use vellum_card::prelude::*;
use vellum_card::{CopyChange, CopyException, ExceptIx, Words};
use vellum_kernel::copiable::additions::Addition;
use vellum_kernel::format::Format;
use vellum_kernel::ids::LargeCardIx;
use vellum_kernel::query::Copiable;

use super::LAND;
use crate::facade::card::FaceIx;
use crate::facade::{CardTable, GameTable, Large};

static GEM: CardDef = card("Test Gem", &[Face::EMPTY.types(Types::ARTIFACT)]);

/// "If it isn't a creature, it becomes a 2/2 creature in addition to its other types", and
/// "except it's an artifact and it loses all other card types".
static MAKER: CardDef = card(
    "Test Maker",
    &[Face::EMPTY.types(Types::ARTIFACT).excepts(&[
        CopyException(&[CopyChange::IfNotCreature(ExceptIx::new(1))]),
        CopyException(&[
            CopyChange::AddCardTypes(Types::CREATURE),
            CopyChange::PowerToughness(2, 2),
        ]),
        CopyException(&[CopyChange::SetCardTypes(Types::ARTIFACT)]),
    ])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &GEM, &MAKER]);
const DECK: &[(u8, &str)] = &[(58, LAND.name), (1, GEM.name), (1, MAKER.name)];

#[test]
fn a_copy_that_stopped_being_a_creature_becomes_one_again() {
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [DECK, DECK]).unwrap();
    let gem: LargeCardIx = t.index_named(GEM.name).unwrap();
    let maker: LargeCardIx = t.index_named(MAKER.name).unwrap();
    let excepted = |values: Copiable<Large>, ix: u8| {
        let addition = Addition::listed(&t, maker, FaceIx::FRONT, ExceptIx::new(ix));
        values
            .with_addition_read(addition, &t, &Words::NONE)
            .unwrap()
    };
    let creature = excepted(Copiable::of_card(gem), 0);
    assert!(creature.types(&t).intersects(Types::CREATURE));
    let food = excepted(creature, 2);
    assert!(!food.types(&t).intersects(Types::CREATURE));
    assert!(excepted(food, 0).types(&t).intersects(Types::CREATURE));
}
