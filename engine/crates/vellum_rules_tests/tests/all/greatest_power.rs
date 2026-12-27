//! "Return to your hand the creature card in your graveyard with the greatest power. If two or more
//! cards are tied for greatest power, you choose one of them." (see CR 608.2d, CR 208.2a), with
//! test-only cards.

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast};
use super::events::resolve_all;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Profile};

const CREATURE: Face = Face {
    has_mana_cost: true,
    types: Types::CREATURE,
    ..Face::EMPTY.cost(ManaCost::NONE)
};
const CREATURE_CARDS: Objects = cards_in(vellum_card::Zone::Graveyard, &Players::You, creature());

static HAG: CardDef = card(
    "Test Hag",
    &[CREATURE
        .power_toughness(3, 4)
        .abilities(&[when_enters(&sequence(&[
            choose(
                you(),
                cards_in(
                    vellum_card::Zone::Graveyard,
                    &Players::You,
                    Filter::All(&[
                        creature(),
                        Filter::Stat {
                            stat: Stat::Power,
                            cmp: Comparison::Equal,
                            value: StatValue::Amount(&Amount::Greatest(
                                Stat::Power,
                                &CREATURE_CARDS,
                            )),
                        },
                    ]),
                ),
                Prompt::new(Purpose::Choose).most(1),
            ),
            return_to_hand(those()),
        ]))])],
);
static NEGATIVE: CardDef = card("Test Negative", &[CREATURE.power_toughness(-1, 4)]);
static ZERO: CardDef = card("Test Zero", &[CREATURE.power_toughness(0, 1)]);
static OTHER_ZERO: CardDef = card("Test Other Zero", &[CREATURE.power_toughness(0, 2)]);
static TWO: CardDef = card("Test Two", &[CREATURE.power_toughness(2, 2)]);
/// "This creature's power is equal to the number of creature cards in your graveyard."
static STAR: CardDef = card(
    "Test Star",
    &[CREATURE
        .power_toughness(0, 1)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Count(&CREATURE_CARDS))],
        })])],
);

/// To hold: a player with nothing to do passes silently, and the turn would go on.
static INSTANT: CardDef = card(
    "Test Instant",
    &[Face {
        has_mana_cost: true,
        ..Face::EMPTY.cost(ManaCost::NONE)
    }
    .types(Types::INSTANT)
    .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &HAG,
    &INSTANT,
    &NEGATIVE,
    &ZERO,
    &OTHER_ZERO,
    &TWO,
    &STAR,
]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (2, HAG.name),
    (1, INSTANT.name),
    (2, NEGATIVE.name),
    (2, ZERO.name),
    (2, OTHER_ZERO.name),
    (4, TWO.name),
    (2, STAR.name),
];

/// The hag has entered, and its ability is on the stack. The cards `mine` are in my graveyard, and a
/// creature of power 3 is in the opponent's.
fn game(mine: &[&CardDef]) -> (Game, Slot, Vec<Slot>) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let cards = (mine.iter())
        .map(|card| g.give(g.me, card.name, Zone::Graveyard))
        .collect();
    g.give(g.them, HAG.name, Zone::Graveyard);
    g.give(g.me, INSTANT.name, Zone::Hand);
    let hag = g.give(g.me, HAG.name, Zone::Hand);
    g.pick(cast(hag));
    g.pass_both();
    g.decide();
    assert_eq!(g.s.stack().len(), 1);
    (g, hag, cards)
}

fn in_hand(g: &Game, slot: Slot) -> bool {
    g.s.object(slot).zone() == Zone::Hand
}

#[test]
fn the_greatest_is_returned_and_nobody_is_asked() {
    for mine in [
        &[&TWO, &ZERO, &NEGATIVE][..],
        &[&ZERO, &NEGATIVE],
        &[&NEGATIVE],
        // Its power in the graveyard is the number of creature cards there, 3.
        &[&STAR, &TWO, &ZERO],
    ] {
        let (mut g, _, cards) = game(mine);
        // Nothing but priority is asked, or this fails.
        resolve_all(&g.t, &mut g.s, &mut g.x);
        assert!(in_hand(&g, cards[0]), "{}", mine[0].name);
        assert!(cards[1..].iter().all(|&card| !in_hand(&g, card)));
    }
    let (mut g, hag, _) = game(&[]);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert!(!in_hand(&g, hag));
}

#[test]
fn tied_cards_are_offered_and_no_other() {
    for (mine, tied) in [
        (&[&TWO, &ZERO, &TWO][..], [0, 2]),
        (&[&ZERO, &OTHER_ZERO, &NEGATIVE], [0, 1]),
    ] {
        let (mut g, _, cards) = game(mine);
        g.pass_both();
        let d = g.decide();
        assert_eq!((d.kind, d.player), (DecisionKind::ChooseObject, g.me));
        assert_eq!(d.len(), 2, "{d:?}");
        g.pick_object(cards[tied[1]]);
        assert!(in_hand(&g, cards[tied[1]]) && !in_hand(&g, cards[tied[0]]));
    }
}

/// The hag died before its ability resolved, so it is one of the cards.
#[test]
fn the_hag_itself_counts_once_it_has_died() {
    let (mut g, hag, cards) = game(&[&TWO]);
    g.s.board().place(hag, Zone::Graveyard).unwrap();
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert!(in_hand(&g, hag) && !in_hand(&g, cards[0]));
}
