//! Chosen activation costs through the same decisions used to cast spells.

mod added;

use vellum_card::definition::card;
use vellum_card::effect::build::{create_copies_arriving, gain_life, you};
use vellum_card::prelude::mana_value_is_x;
use vellum_card::{
    Ability, AbilityCost, AbilitySources, Amount, Arrival, CardDef, Cost, CostAction, CostPart,
    CostedAbilities, CounterKind, Effect, Face, Filter, ManaColor, ObjectAbility, Objects, Players,
    Purpose, Recipients, RuleChange, SpecIx, Supertypes, TargetSpec, Types, mana,
};

use super::LAND;
use super::cast::{BEAR, Game, ISLAND, index_of, object_index};
use super::hand_mana::GUIDE;
use crate::facade::ids::Slot;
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

/// "{X}, Discard a card with mana value X: This enchantment deals X damage to any target."
static INVOCATION: CardDef = card(
    "Test Invocation",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::activated(Cost::of(
            mana("{X}"),
            &[CostPart::discard(mana_value_is_x())],
        ))
        .x_from_cost()
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::X,
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "{X}, Exile a card with mana value X from your graveyard: This artifact deals X damage to any
/// target."
static EXHUMER: CardDef = card(
    "Test Exhumer",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::of(
            mana("{X}"),
            &[CostPart::exile(1, Zone::Graveyard, mana_value_is_x())],
        ))
        .x_from_cost()
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::X,
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Activated abilities you activate cost {1} more to activate."
static TAX: CardDef = card(
    "Test Activation Tax",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&RuleChange::ability_costs(
            Players::You,
            AbilityCost {
                sources: AbilitySources::Any,
                mana_abilities: false,
                less: 0,
                min_mana: 0,
                more: 1,
                only: CostedAbilities::Any,
                targeting: None,
            },
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

const fn costing(cost: &str) -> Face {
    Face {
        types: Types::CREATURE,
        cost: mana(cost),
        power: Some(1),
        toughness: Some(1),
        has_mana_cost: true,
        ..Face::EMPTY
    }
}
static TWO_DROP: CardDef = card("Test Two Drop", &[costing("{2}")]);
static FIVE_DROP: CardDef = card("Test Five Drop", &[costing("{5}")]);

/// "{X}, Exile a card with mana value X from your graveyard: Create a token that's a copy of the
/// exiled card."
static RECALLER: CardDef = card(
    "Test Recaller",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::of(
            mana("{X}"),
            &[CostPart::exile(1, Zone::Graveyard, mana_value_is_x())],
        ))
        .x_from_cost()
        .effect(&create_copies_arriving(
            you(),
            Objects::Paid(CostAction::Exile),
            Amount::Fixed(1),
            None,
            &Arrival::NONE,
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static INVOKING_CARDS: CardTable = CardTable::new(&[
    &INVOCATION,
    &TAX,
    &TWO_DROP,
    &FIVE_DROP,
    &GUIDE,
    &LAND,
    &ISLAND,
    &EXHUMER,
    &RECALLER,
]);
const INVOKING_DECK: &Decklist = &[
    (2, INVOCATION.name),
    (2, TAX.name),
    (4, TWO_DROP.name),
    (4, FIVE_DROP.name),
    (4, GUIDE.name),
    (10, LAND.name),
    (12, ISLAND.name),
    (2, EXHUMER.name),
    (2, RECALLER.name),
];

/// A game with the Invocation, `islands` untapped Islands and the cards of `hand`.
fn invoking(islands: usize, hand: &[&CardDef]) -> (Game, Opt, Vec<Slot>) {
    let mut game = Game::with(&INVOKING_CARDS, INVOKING_DECK, Profile::EXACT);
    let slot = game.give(game.me, INVOCATION.name, Zone::Battlefield);
    for _ in 0..islands {
        game.give(game.me, ISLAND.name, Zone::Battlefield);
    }
    let hand = (hand.iter())
        .map(|def| game.give(game.me, def.name, Zone::Hand))
        .collect();
    let activate = Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    };
    (game, activate, hand)
}

/// Aims the announced activation at the opponent, pays for it and lets it resolve.
fn aim_at_them(game: &mut Game) {
    let them = game.them;
    game.pick(Opt::Player(them));
    while game.current().kind != DecisionKind::Priority {
        game.choose(crate::facade::Choice(0));
    }
    game.pass_both();
}

/// X is announced by picking the card (CR 601.2b), so only a card whose mana value can be paid
/// as X is offered. The card is discarded once the target is chosen.
#[test]
fn only_a_card_whose_mana_value_can_be_paid_is_offered() {
    let (mut game, activate, hand) = invoking(3, &[&TWO_DROP, &FIVE_DROP, &LAND]);
    game.pick(activate);
    let picking = game.current();
    assert_eq!(picking.kind, DecisionKind::ChooseObject);
    assert_eq!(picking.prompt.purpose, Purpose::Discard);
    assert_eq!(picking.len(), 2);
    assert!(object_index(&picking, hand[0]).is_some());
    assert!(object_index(&picking, hand[2]).is_some());
    game.pick_object(hand[0]);
    assert_eq!(game.current().kind, DecisionKind::Target);
    assert_eq!(game.s.object(hand[0]).zone(), Zone::Hand);
    aim_at_them(&mut game);
    assert_eq!(game.s.object(hand[0]).zone(), Zone::Graveyard);
    assert_eq!(game.s.player(game.them).life(), 18);
}

#[test]
fn it_is_not_offered_when_no_card_can_be_paid_for() {
    let (mut game, activate, _) = invoking(3, &[]);
    assert!(index_of(&game.current(), activate).is_none());
    let (mut game, activate, _) = invoking(3, &[&FIVE_DROP]);
    assert!(index_of(&game.current(), activate).is_none());
    for _ in 0..2 {
        game.give(game.me, ISLAND.name, Zone::Battlefield);
    }
    assert!(index_of(&game.current(), activate).is_some());
}

/// A land has mana value 0: X is 0, and the ability is legal and deals no damage.
#[test]
fn discarding_a_land_makes_x_zero() {
    let (mut game, activate, hand) = invoking(0, &[&LAND]);
    game.pick(activate);
    aim_at_them(&mut game);
    assert_eq!(game.s.object(hand[0]).zone(), Zone::Graveyard);
    assert_eq!(game.s.player(game.them).life(), 20);
}

/// An ability that copies the card it exiled still charges that card's mana value.
#[test]
fn copying_the_exiled_card_charges_its_mana_value() {
    let (mut game, _, _) = invoking(3, &[]);
    let slot = game.give(game.me, RECALLER.name, Zone::Battlefield);
    let activate = Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    };
    let two = game.give(game.me, TWO_DROP.name, Zone::Graveyard);
    game.pick(activate);
    if game.current().kind == DecisionKind::ChooseObject {
        game.pick_object(two);
    }
    while game.current().kind != DecisionKind::Priority {
        game.choose(crate::facade::Choice(0));
    }
    let tapped = |game: &Game| {
        let battlefield = game.s.battlefield().iter();
        battlefield
            .filter(|&&slot| game.s.object(slot).is_tapped())
            .count()
    };
    assert_eq!(tapped(&game), 2, "two Islands paid the two");
    game.pass_both();
    assert_eq!(game.s.battlefield().iter().count(), 6, "the copy arrived");
    assert_eq!(game.s.object(two).zone(), Zone::Exile);
}

/// The card exiled from a graveyard sets X too, and only one whose mana value can be paid is
/// offered. It is exiled once the target is chosen.
#[test]
fn a_card_exiled_from_the_graveyard_settles_x() {
    let (mut game, _, _) = invoking(3, &[]);
    let slot = game.give(game.me, EXHUMER.name, Zone::Battlefield);
    let activate = Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    };
    let five = game.give(game.me, FIVE_DROP.name, Zone::Graveyard);
    assert!(index_of(&game.current(), activate).is_none());
    let two = game.give(game.me, TWO_DROP.name, Zone::Graveyard);
    game.pick(activate);
    if game.current().kind == DecisionKind::ChooseObject {
        assert_eq!(game.current().prompt.purpose, Purpose::ExileCost);
        assert!(object_index(&game.current(), five).is_none());
        game.pick_object(two);
    }
    aim_at_them(&mut game);
    assert_eq!(game.s.object(two).zone(), Zone::Exile);
    assert_eq!(game.s.object(five).zone(), Zone::Graveyard);
    assert_eq!(game.s.player(game.them).life(), 18);
}

/// A cost increase is part of what has to be paid (CR 601.2f).
#[test]
fn a_tax_on_the_activation_counts_against_the_mana() {
    let (mut game, activate, _) = invoking(2, &[&TWO_DROP]);
    assert!(index_of(&game.current(), activate).is_some());
    game.give(game.me, TAX.name, Zone::Battlefield);
    assert!(index_of(&game.current(), activate).is_none());
    game.give(game.me, ISLAND.name, Zone::Battlefield);
    assert!(index_of(&game.current(), activate).is_some());
}

/// The card to be discarded can't also be exiled from the hand for mana.
#[test]
fn the_discarded_card_is_no_source_of_the_mana() {
    let (mut game, activate, _) = invoking(2, &[&GUIDE]);
    assert!(index_of(&game.current(), activate).is_none());
    // A second Guide can make the third mana for the first.
    let (mut game, activate, hand) = invoking(2, &[&GUIDE, &GUIDE]);
    game.pick(activate);
    if game.current().kind == DecisionKind::ChooseObject {
        game.choose(crate::facade::Choice(0));
    }
    aim_at_them(&mut game);
    let mut zones: Vec<Zone> = hand.iter().map(|&s| game.s.object(s).zone()).collect();
    zones.sort_by_key(|&zone| zone != Zone::Graveyard);
    assert_eq!(zones, [Zone::Graveyard, Zone::Exile]);
    assert_eq!(game.s.player(game.them).life(), 17);
}
