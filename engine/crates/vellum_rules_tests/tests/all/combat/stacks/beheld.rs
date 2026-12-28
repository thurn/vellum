//! A stack of tokens that pays for both of a spell's costs, "behold a Dragon and exile it" and
//! "sacrifice a creature": one token pays each (see CR 601.2h).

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

static CARDS: CardTable = CardTable::new(&[&LAND, &WHELP, &TYRANT]);

const DECK: &Decklist = &[(55, LAND.name), (4, TYRANT.name), (1, WHELP.name)];

/// The first player's main phase with a stack of `count` Whelps, and whether the Tyrant in their
/// hand is offered.
fn offered(count: u64) -> bool {
    let mut g = LargeGame::with(&CARDS, DECK, 3);
    let me = g.attacker;
    // The deck names the Whelp so that the game knows it. That card is out of reach.
    let hand = g.s.zone(ZoneKey::Of(me, Zone::Hand));
    let whelp = hand.filter(|slot| g.s.definition_name(&g.t, slot) == WHELP.name);
    if let Some(slot) = whelp.sole() {
        g.s.move_object(&mut Sink::off(), slot, Zone::Graveyard, Place::Top)
            .unwrap();
    }
    g.put_token_stack(me, &WHELP, count);
    let find = |slot: &LargeSlot| g.s.definition_name(&g.t, *slot) == TYRANT.name;
    let tyrant = g.s.library(me).iter().copied().find(find).unwrap();
    g.s.move_object(&mut Sink::off(), tyrant, Zone::Hand, Place::Top)
        .unwrap();
    let mut board = g.s.board();
    board.set_step(TurnStep::PrecombatMain);
    board.set_priority(me);
    let decision = g.expect(DecisionKind::Priority);
    LargeGame::options(&decision).contains(&Opt::Cast {
        slot: tyrant,
        face: FaceIx::FRONT,
        costs: Castings::NONE,
    })
}

#[test]
fn two_tokens_of_a_stack_pay_for_two_parts() {
    assert!(!offered(1));
    assert!(offered(2));
}
