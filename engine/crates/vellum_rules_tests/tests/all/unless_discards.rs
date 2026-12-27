//! "Sacrifice it unless you discard two cards", as Avatar of Discord says: one question, then a pick
//! of each card, all discarded together (see CR 118.12a). A player can't pay a cost without all of
//! it (see CR 118.3), so one with fewer cards isn't asked.
//!
//! Implements: none. Exercises the payment, the refusal and the hand that is too small.

use vellum_card::effect::build::{gain_life, sacrifice, this, unless, you};
use vellum_card::{
    Ability, CardDef, Chosen, Cost, CostAction, CostPart, Face, Filter, ManaCost, Measure,
    ObjectAbility, Players, Purpose, Trigger, Types, Zone as CardZone,
};

use super::LAND;
use super::cast::Game;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

const DISCARDS: Trigger = Trigger::discards(Players::You).batched();

/// "{0}: Sacrifice this unless you discard two cards." and "Whenever you discard one or more cards,
/// you gain 1 life."
static DEVICE: CardDef = vellum_card::definition::card(
    "Test Discord",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::activated(Cost::NONE).effect(&unless(
                &sacrifice(this()),
                you(),
                Cost::part(&CostPart::Chosen(
                    CostAction::Discard,
                    Chosen {
                        zone: CardZone::Hand,
                        filter: Filter::Any,
                        other: false,
                        measure: Measure::Count(2),
                    },
                )),
            )),
            Ability::triggered(&DISCARDS).effect(&gain_life(you(), 1)),
        ])],
);

static CARD_A: CardDef = vellum_card::definition::card(
    "Test Card A",
    &[Face::EMPTY.cost(ManaCost::NONE).types(Types::ARTIFACT)],
);
static CARD_B: CardDef = vellum_card::definition::card(
    "Test Card B",
    &[Face::EMPTY.cost(ManaCost::NONE).types(Types::ARTIFACT)],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &DEVICE, &CARD_A, &CARD_B]);
const DECK: &Decklist = &[
    (28, LAND.name),
    (1, DEVICE.name),
    (1, CARD_A.name),
    (1, CARD_B.name),
];

/// The device on the battlefield with its ability resolving, and `held` distinct cards in hand.
fn resolving(held: usize) -> (Game, Slot, Vec<Slot>) {
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = game.me;
    let device = game.give(me, DEVICE.name, Zone::Battlefield);
    let names = [LAND.name, CARD_A.name, CARD_B.name];
    let cards = names[..held]
        .iter()
        .map(|&name| game.give(me, name, Zone::Hand))
        .collect();
    game.pick(Opt::Activate {
        slot: device,
        ability: ObjectAbility::own(0),
    });
    game.pass_both();
    (game, device, cards)
}

#[test]
fn two_cards_are_discarded_at_once_and_the_effect_does_not_happen() {
    let (mut game, device, cards) = resolving(3);
    let asked = game.current();
    assert_eq!(
        (asked.kind, asked.prompt.purpose, asked.prompt.most),
        (DecisionKind::YesNo, Purpose::Discard, 2)
    );
    game.pick(Opt::Yes);
    game.pick_object(cards[2]);
    // The first card stays in hand until both are chosen.
    assert_eq!(game.s.object(cards[2]).zone(), Zone::Hand);
    game.pick_object(cards[0]);
    assert_eq!(
        cards
            .iter()
            .map(|&card| game.s.object(card).zone())
            .collect::<Vec<_>>(),
        [Zone::Graveyard, Zone::Hand, Zone::Graveyard]
    );
    assert_eq!(game.s.object(device).zone(), Zone::Battlefield);
    assert_eq!(game.s.stack().len(), 1, "one discard of two cards");
}

#[test]
fn a_no_keeps_the_hand_and_the_effect_happens() {
    let (mut game, device, cards) = resolving(2);
    game.pick(Opt::No);
    assert_eq!(game.s.object(device).zone(), Zone::Graveyard);
    assert!(
        cards
            .iter()
            .all(|&card| game.s.object(card).zone() == Zone::Hand)
    );
}

#[test]
fn a_player_with_one_card_is_not_asked() {
    let (mut game, device, cards) = resolving(1);
    assert_eq!(game.current().kind, DecisionKind::Priority);
    assert_eq!(game.s.object(device).zone(), Zone::Graveyard);
    assert_eq!(game.s.object(cards[0]).zone(), Zone::Hand);
}
