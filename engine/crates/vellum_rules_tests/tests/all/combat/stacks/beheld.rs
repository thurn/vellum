//! A stack of tokens that pays for both of a spell's costs, "behold a Dragon and exile it" and
//! "sacrifice a creature", or for "behold three Dragons": one token pays each (see CR 601.2h).

use super::*;
use crate::facade::card::{Castings, FaceIx};
use crate::facade::state::{TurnStep, ZoneKey};
use vellum_card::{CostPart, Filter, Subtype, SubtypeWords, Subtypes};

const DRAGON: Filter = Filter::Subtype(Subtype::Dragon);

const DRAGON_CREATURE: Face = Face {
    types: Types::CREATURE,
    subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Dragon])),
    power: Some(2),
    toughness: Some(2),
    has_mana_cost: true,
    ..Face::EMPTY
};

static WHELP: CardDef = vellum_card::card("Stacked Whelp", &[DRAGON_CREATURE]);

static TYRANT: CardDef = vellum_card::card(
    "Stacked Tyrant",
    &[Face {
        additional_cost: &[
            CostPart::behold_and_exile(&DRAGON),
            CostPart::sacrifice(Filter::Types(Types::CREATURE)),
        ],
        ..DRAGON_CREATURE
    }],
);

/// "As an additional cost to cast this spell, behold three Dragons."
static CHOIR: CardDef = vellum_card::card(
    "Stacked Choir",
    &[Face {
        additional_cost: &[CostPart::behold_n(&DRAGON, 3)],
        ..DRAGON_CREATURE
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &WHELP, &TYRANT, &CHOIR]);

const DECK: &Decklist = &[
    (54, LAND.name),
    (4, TYRANT.name),
    (1, CHOIR.name),
    (1, WHELP.name),
];

/// The first player's main phase with a stack of `count` Whelps, and whether `card`, in their
/// hand with no other Dragon, is offered.
fn offered(card: &CardDef, count: u64) -> bool {
    let mut g = LargeGame::with(&CARDS, DECK, 3);
    let me = g.attacker;
    let hand = g.s.zone(ZoneKey::Of(me, Zone::Hand));
    let dragons = hand.filter(|slot| g.s.definition_name(&g.t, slot) != LAND.name);
    for slot in dragons.sorted(|slot| slot) {
        g.s.move_object(&mut Sink::off(), slot, Zone::Library, Place::Top)
            .unwrap();
    }
    g.put_token_stack(me, &WHELP, count);
    let find = |slot: &LargeSlot| g.s.definition_name(&g.t, *slot) == card.name;
    let spell = g.s.library(me).iter().copied().find(find).unwrap();
    g.s.move_object(&mut Sink::off(), spell, Zone::Hand, Place::Top)
        .unwrap();
    let mut board = g.s.board();
    board.set_step(TurnStep::PrecombatMain);
    board.set_priority(me);
    let decision = g.expect(DecisionKind::Priority);
    LargeGame::options(&decision).contains(&Opt::Cast {
        slot: spell,
        face: FaceIx::FRONT,
        costs: Castings::NONE,
    })
}

#[test]
fn two_tokens_of_a_stack_pay_for_two_parts() {
    assert!(!offered(&TYRANT, 1));
    assert!(offered(&TYRANT, 2));
}

#[test]
fn each_token_of_a_stack_is_beheld_once() {
    assert!(!offered(&CHOIR, 2));
    assert!(offered(&CHOIR, 3));
}
