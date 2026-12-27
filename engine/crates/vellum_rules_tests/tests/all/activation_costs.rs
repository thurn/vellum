//! Chosen activation costs through the same decisions used to cast spells.

use vellum_card::definition::card;
use vellum_card::effect::build::{gain_life, you};
use vellum_card::{
    Ability, Amount, CardDef, Cost, CostPart, CounterKind, Effect, Face, Filter, ManaColor,
    ObjectAbility, Objects, Players, Purpose, Supertypes, Types, mana,
};

use super::LAND;
use super::cast::{BEAR, Game, ISLAND, index_of, object_index};
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

static OUTLET: CardDef = card(
    "Test Card Outlet",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::part(&CostPart::discard(Filter::Any)))
                .effect(&gain_life(you(), 1)),
            Ability::activated(Cost::part(&CostPart::exile(
                3,
                Zone::Graveyard,
                Filter::Any,
            )))
            .effect(&gain_life(you(), 2)),
            // "Discard X cards: You gain X life."
            Ability::activated(Cost::part(&CostPart::discard_x())).effect(&Effect::GainLife {
                player: you(),
                amount: Amount::X,
            }),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Remove any number of charge counters from this artifact: You gain 1 life." and "Remove one or
/// more charge counters from this artifact: You gain 1 life."
static CHARGED: CardDef = card(
    "Test Charged Relic",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::part(&CostPart::remove_any_number(
                CounterKind::Charge,
            )))
            .effect(&gain_life(you(), 1)),
            Ability::activated(Cost::part(&CostPart::remove_any_number(
                CounterKind::Charge,
            )))
            .x_not_zero()
            .effect(&gain_life(you(), 1)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

const DISCOUNT: Amount = Amount::Count(&Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Supertypes(Supertypes::LEGENDARY),
        Filter::Whose(&Players::You),
    ]),
});

const LEGENDARY_FACE: Face = Face {
    supertypes: Supertypes::LEGENDARY,
    types: Types::CREATURE,
    power: Some(2),
    toughness: Some(2),
    has_mana_cost: true,
    ..Face::EMPTY
};
static LEGEND: CardDef = card("Test Legendary Creature", &[LEGENDARY_FACE]);
static OTHER_LEGEND: CardDef = card("Other Test Legendary Creature", &[LEGENDARY_FACE]);

static DISCOUNTED: CardDef = card(
    "Test Discounted Activation",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::mana(mana("{1}{G}")))
                .costs_less_by(&DISCOUNT)
                .effect(&gain_life(you(), 1)),
            Ability::activated(Cost::of(mana("{1}{G}"), &[CostPart::DISCARD]))
                .costs_less_by(&DISCOUNT)
                .in_hand()
                .effect(&gain_life(you(), 1)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &OUTLET,
    &LAND,
    &ISLAND,
    &BEAR,
    &LEGEND,
    &OTHER_LEGEND,
    &DISCOUNTED,
    &CHARGED,
]);
const DECK: &Decklist = &[
    (4, OUTLET.name),
    (14, LAND.name),
    (14, ISLAND.name),
    (8, BEAR.name),
    (1, CHARGED.name),
];

fn game(ability: u8) -> (Game, Opt) {
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    let slot = game.give(game.me, OUTLET.name, Zone::Battlefield);
    let activate = Opt::Activate {
        slot,
        ability: ObjectAbility::own(ability),
    };
    (game, activate)
}

/// See CR 118.3: "A player can't pay a cost without having the necessary resources to pay it
/// fully." No counter is any number of them, and is not one or more.
#[test]
fn removing_one_or_more_counters_needs_a_counter() {
    let mut game = Game::with(&CARDS, DECK, Profile::EXACT);
    let relic = game.give(game.me, CHARGED.name, Zone::Battlefield);
    let [any_number, one_or_more] = [0, 1].map(|ability| Opt::Activate {
        slot: relic,
        ability: ObjectAbility::own(ability),
    });
    assert!(index_of(&game.current(), any_number).is_some());
    assert!(index_of(&game.current(), one_or_more).is_none());

    let object = game.s.current(game.s.object_ref(relic)).unwrap();
    let _added = (game.s)
        .add_counters(object, CounterKind::Charge, 1, false)
        .unwrap();
    assert!(index_of(&game.current(), one_or_more).is_some());
}

#[test]
fn discard_activation_moves_only_the_chosen_card_from_the_players_hand() {
    let (mut game, activate) = game(0);
    let opponent_hand = game.give(game.them, BEAR.name, Zone::Hand);
    let own_graveyard = game.give(game.me, BEAR.name, Zone::Graveyard);
    assert!(index_of(&game.current(), activate).is_none());

    let keep = game.give(game.me, LAND.name, Zone::Hand);
    let discard = game.give(game.me, ISLAND.name, Zone::Hand);
    game.pick(activate);
    let picking = game.current();
    assert_eq!(picking.kind, DecisionKind::ChooseObject);
    assert_eq!(picking.prompt.purpose, Purpose::Discard);
    assert_eq!(picking.len(), 2);
    assert!(object_index(&picking, keep).is_some());
    assert!(object_index(&picking, discard).is_some());
    game.pick_object(discard);
    assert_eq!(game.s.object(discard).zone(), Zone::Graveyard);
    assert_eq!(game.s.object(keep).zone(), Zone::Hand);
    assert_eq!(game.s.object(opponent_hand).zone(), Zone::Hand);
    assert_eq!(game.s.object(own_graveyard).zone(), Zone::Graveyard);
    assert_eq!(game.s.player(game.me).life(), 20);
    game.pass_both();
    assert_eq!(game.s.player(game.me).life(), 21);
}

/// X is announced up to the cards in hand (CR 107.3a), and that many are discarded.
#[test]
fn discard_x_takes_as_many_cards_as_the_announced_x() {
    let (mut game, activate) = game(2);
    let first = game.give(game.me, LAND.name, Zone::Hand);
    let second = game.give(game.me, ISLAND.name, Zone::Hand);
    game.pick(activate);
    let announcing = game.current();
    assert_eq!(announcing.kind, DecisionKind::X);
    assert_eq!(
        announcing.len(),
        3,
        "0, 1 or 2 of two cards: {announcing:?}"
    );
    game.pick(Opt::Number(2));
    game.pick_object(first);
    if game.current().kind == DecisionKind::ChooseObject {
        game.pick_object(second);
    }
    assert_eq!(game.s.object(first).zone(), Zone::Graveyard);
    assert_eq!(game.s.object(second).zone(), Zone::Graveyard);
    game.pass_both();
    assert_eq!(game.s.player(game.me).life(), 22);
}

#[test]
fn discard_x_may_be_zero_and_discards_nothing() {
    let (mut game, activate) = game(2);
    let held = game.give(game.me, LAND.name, Zone::Hand);
    game.pick(activate);
    game.pick(Opt::Number(0));
    game.pass_both();
    assert_eq!(game.s.object(held).zone(), Zone::Hand);
    assert_eq!(game.s.player(game.me).life(), 20);
}

#[test]
fn graveyard_activation_exiles_three_distinct_cards_as_one_payment() {
    let (mut game, activate) = game(1);
    let opponent_graveyard = game.give(game.them, ISLAND.name, Zone::Graveyard);
    let own_hand = game.give(game.me, BEAR.name, Zone::Hand);
    let first = game.give(game.me, BEAR.name, Zone::Graveyard);
    let keep = game.give(game.me, LAND.name, Zone::Graveyard);
    assert!(index_of(&game.current(), activate).is_none());

    let third = game.give(game.me, ISLAND.name, Zone::Graveyard);
    let fourth = game.give(game.me, OUTLET.name, Zone::Graveyard);
    game.pick(activate);
    let picking = game.current();
    assert_eq!(picking.prompt.purpose, Purpose::ExileCost);
    assert_eq!(picking.prompt.most, 3);
    assert_eq!(picking.len(), 2);
    assert!(object_index(&picking, first).is_some());
    assert!(object_index(&picking, keep).is_some());
    game.pick_object(first);
    let picking = game.current();
    assert_eq!(picking.prompt.most, 2);
    assert!(object_index(&picking, first).is_none());
    assert_eq!(game.s.object(first).zone(), Zone::Graveyard);
    game.pick_object(third);

    for slot in [first, third, fourth] {
        assert_eq!(game.s.object(slot).zone(), Zone::Exile);
    }
    assert_eq!(game.s.object(keep).zone(), Zone::Graveyard);
    assert_eq!(game.s.object(opponent_graveyard).zone(), Zone::Graveyard);
    assert_eq!(game.s.object(own_hand).zone(), Zone::Hand);
    assert!(index_of(&game.current(), activate).is_none());
    assert_eq!(game.s.player(game.me).life(), 20);
    game.pass_both();
    assert_eq!(game.s.player(game.me).life(), 22);
}

#[test]
fn dynamic_reduction_only_removes_generic_mana() {
    const DISCOUNT_DECK: &Decklist = &[
        (4, DISCOUNTED.name),
        (4, LEGEND.name),
        (4, OTHER_LEGEND.name),
        (28, ISLAND.name),
    ];
    for (zone, ability, legends) in [
        (Zone::Battlefield, 0, 0),
        (Zone::Battlefield, 0, 1),
        (Zone::Battlefield, 0, 2),
        (Zone::Hand, 1, 1),
    ] {
        let mut game = Game::with(&CARDS, DISCOUNT_DECK, Profile::EXACT);
        let source = game.give(game.me, DISCOUNTED.name, zone);
        let activation = Opt::Activate {
            slot: source,
            ability: ObjectAbility::own(ability),
        };
        game.give(game.them, LEGEND.name, Zone::Battlefield);
        for legend in [LEGEND.name, OTHER_LEGEND.name].into_iter().take(legends) {
            game.give(game.me, legend, Zone::Battlefield);
        }
        assert!(index_of(&game.current(), activation).is_none());

        let _ = game.s.add_mana(game.me, None, ManaColor::Green, 1).unwrap();
        if legends == 0 {
            assert!(index_of(&game.current(), activation).is_none());
            let _ = game.s.add_mana(game.me, None, ManaColor::Blue, 1).unwrap();
        }
        assert!(
            index_of(&game.current(), activation).is_some(),
            "{zone:?}, {legends} legends"
        );
        game.pick(activation);
        game.pass_both();
        if zone == Zone::Hand {
            assert_eq!(game.s.object(source).zone(), Zone::Graveyard);
        }
        assert_eq!(game.s.player(game.me).life(), 21);
    }
}
