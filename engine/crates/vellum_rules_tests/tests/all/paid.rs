//! What an activated ability's cost took ([`Objects::Paid`]), with test-only cards: a
//! sacrificed creature is read as it last existed on the battlefield (CR 608.2h).

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::{self, Reason};
use crate::facade::state::CounterKind;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};
use vellum_card::ObjectAbility;

/// "Sacrifice a creature: You gain life equal to the sacrificed creature's toughness.", the same
/// of its mana value, and the same of its number of colors.
static ALTAR: CardDef = card(
    "Test Altar",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::part(&SACRIFICE_A_CREATURE)).effect(&Effect::GainLife {
                player: Players::You,
                amount: Amount::Toughness(Objects::Paid(CostAction::Sacrifice)),
            }),
            Ability::activated(Cost::part(&SACRIFICE_A_CREATURE)).effect(&Effect::GainLife {
                player: Players::You,
                amount: Amount::ManaValue(Objects::Paid(CostAction::Sacrifice)),
            }),
            Ability::activated(Cost::part(&SACRIFICE_A_CREATURE)).effect(&Effect::GainLife {
                player: Players::You,
                amount: Amount::ColorsOf(Objects::Paid(CostAction::Sacrifice)),
            }),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

const SACRIFICE_A_CREATURE: CostPart = CostPart::sacrifice(Filter::Types(Types::CREATURE));

/// A 2/3 for {1}{G}.
static BODY: CardDef = card(
    "Test Body",
    &[Face {
        types: Types::CREATURE,
        cost: ManaCost::new(1, [0, 0, 0, 0, 1, 0]),
        power: Some(2),
        toughness: Some(3),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A green and white 1/1.
static GOLD: CardDef = card(
    "Test Gold Body",
    &[Face {
        types: Types::CREATURE,
        cost: ManaCost::new(0, [1, 0, 0, 0, 1, 0]),
        colors: Colors::WHITE.union(Colors::GREEN),
        power: Some(1),
        toughness: Some(1),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "All creatures are black."
static NIGHT: CardDef = card(
    "Test Night",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::Types(Types::CREATURE),
            },
            condition: None,
            modifications: &[Modification::SetColors(Colors::BLACK)],
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Discard a card: You gain life equal to the discarded card's mana value."
static FURNACE: CardDef = card(
    "Test Furnace",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::part(&CostPart::discard(Filter::Any))).effect(
                &Effect::GainLife {
                    player: Players::You,
                    amount: Amount::ManaValue(Objects::Paid(CostAction::Discard)),
                },
            ),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "If a card would be put into a graveyard from anywhere, exile it instead."
static VOID: CardDef = card(
    "Test Void",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::replacing(&Replacement::put_into(
            &Filter::Any,
            Zone::Graveyard,
            Zone::Exile,
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "As an additional cost to cast this spell, sacrifice a creature. Choose target creature card in
/// your graveyard. Return that card and the sacrificed card to the battlefield under your control
/// at the beginning of your next upkeep."
static RETURN_BOTH: CardDef = card(
    "Test Return Both",
    &[Face {
        types: Types::INSTANT,
        additional_cost: &[SACRIFICE_A_CREATURE],
        abilities: &[
            Ability::spell()
                .target(&TargetSpec::graveyard_card(Filter::Types(Types::CREATURE)))
                .effect(&delay_with(
                    1,
                    Objects::And(&target(), &Objects::Paid(CostAction::Sacrifice)),
                )),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You).next()).effect(
                &put_onto_battlefield(&onto_battlefield_under(carried_object(), Players::You)),
            ),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A Room whose halves cost {W} and {1}{W}.
static ROOM: CardDef = {
    const HALF: Face = Face::EMPTY
        .types(Types::ENCHANTMENT)
        .subtypes(Subtypes::of(&[Subtype::Room]));
    vellum_card::definition::room(&vellum_card::definition::doors(
        "Test Porch // Test Cellar",
        &vellum_card::definition::halves(
            HALF.named("Test Porch")
                .cost(ManaCost::new(0, [1, 0, 0, 0, 0, 0])),
            HALF.named("Test Cellar")
                .cost(ManaCost::new(1, [1, 0, 0, 0, 0, 0])),
        ),
    ))
};

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &ALTAR,
    &BODY,
    &GOLD,
    &NIGHT,
    &FURNACE,
    &VOID,
    &ROOM,
    &RETURN_BOTH,
]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (2, "Test Altar"),
    (4, "Test Body"),
    (4, "Test Gold Body"),
    (1, "Test Night"),
    (1, "Test Furnace"),
    (1, "Test Void"),
    (1, ROOM.name),
    (1, "Test Return Both"),
];

fn sacrifices(g: &mut Game, altar: Slot, ability: u8, body: Slot) {
    g.pick(Opt::Activate {
        slot: altar,
        ability: ObjectAbility::own(ability),
    });
    if g.current().kind == DecisionKind::ChooseObject {
        g.pick_object(body);
    }
    assert_eq!(g.s.object(body).zone(), Zone::Graveyard);
    g.pass_both();
}

#[test]
fn a_sacrificed_creatures_last_known_toughness_is_gained() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let altar = g.give(me, ALTAR.name, Zone::Battlefield);
    let body = g.give(me, BODY.name, Zone::Battlefield);
    // Pumped to 4/5 on the battlefield; a 2/3 card in the graveyard.
    g.s.board()
        .set_counters(body, CounterKind::PlusOne, 2)
        .unwrap();
    sacrifices(&mut g, altar, 0, body);
    assert_eq!(g.s.player(me).life(), 25);
}

#[test]
fn a_sacrificed_creatures_mana_value_is_gained() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let altar = g.give(me, ALTAR.name, Zone::Battlefield);
    let body = g.give(me, BODY.name, Zone::Battlefield);
    sacrifices(&mut g, altar, 1, body);
    assert_eq!(g.s.player(me).life(), 22);
}

#[test]
fn a_sacrificed_creatures_colors_are_counted_as_it_last_was() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let altar = g.give(me, ALTAR.name, Zone::Battlefield);
    let gold = g.give(me, GOLD.name, Zone::Battlefield);
    sacrifices(&mut g, altar, 2, gold);
    assert_eq!(g.s.player(me).life(), 22);
    // A green and white creature that something has made black has one color. The card it
    // became in the graveyard has two again.
    g.give(me, NIGHT.name, Zone::Battlefield);
    let gold = g.give(me, GOLD.name, Zone::Battlefield);
    sacrifices(&mut g, altar, 2, gold);
    assert_eq!(g.s.player(me).life(), 23);
}

/// The card is a new object once it is discarded (CR 400.7), wherever a replacement sends it, so the
/// ability reads what it was in the hand (CR 608.2h).
#[test]
fn a_discarded_cards_mana_value_is_gained_wherever_it_went() {
    for exiled in [false, true] {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        let me = g.me;
        let furnace = g.give(me, FURNACE.name, Zone::Battlefield);
        if exiled {
            g.give(me, VOID.name, Zone::Battlefield);
        }
        let body = g.give(me, BODY.name, Zone::Hand);
        g.pick(Opt::Activate {
            slot: furnace,
            ability: ObjectAbility::own(0),
        });
        if g.current().kind == DecisionKind::ChooseObject {
            g.pick_object(body);
        }
        let went = if exiled { Zone::Exile } else { Zone::Graveyard };
        assert_eq!(g.s.object(body).zone(), went);
        g.pass_both();
        assert_eq!(g.s.player(me).life(), 22, "exiled: {exiled}");
    }
}

/// CR 709.4b: "The mana cost of a split card is the combined mana costs of its two halves."
#[test]
fn a_discarded_split_cards_mana_value_is_that_of_both_halves() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    let furnace = g.give(me, FURNACE.name, Zone::Battlefield);
    let room = g.give(me, ROOM.name, Zone::Hand);
    g.pick(Opt::Activate {
        slot: furnace,
        ability: ObjectAbility::own(0),
    });
    if g.current().kind == DecisionKind::ChooseObject {
        g.pick_object(room);
    }
    assert_eq!(g.s.object(room).zone(), Zone::Graveyard);
    g.pass_both();
    assert_eq!(g.s.player(me).life(), 23);
}

/// See CR 400.7j: "If the cost of a spell or ability causes an object to move to a public zone, that
/// spell or ability's effects can find that object." So the sacrificed card returns from exile when
/// an effect sent it there, as from the graveyard, and one that has moved again since does not.
#[test]
fn a_sacrificed_card_returns_later_from_the_zone_it_went_to() {
    for (exiled, moved_again) in [(false, false), (true, false), (false, true)] {
        let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
        let me = g.me;
        for player in [g.me, g.them] {
            g.give(player, "Test Land", Zone::Hand);
        }
        let target = g.give(me, GOLD.name, Zone::Graveyard);
        if exiled {
            g.give(me, VOID.name, Zone::Battlefield);
        }
        let body = g.give(me, BODY.name, Zone::Battlefield);
        let spell = g.give(me, RETURN_BOTH.name, Zone::Hand);
        g.pick(cast(spell));
        let went = if exiled { Zone::Exile } else { Zone::Graveyard };
        assert_eq!(g.s.object(body).zone(), went);
        g.pass_both();
        assert_eq!(g.s.delayed().len(), 1, "one ability carries both cards");
        if moved_again {
            event::move_one(
                &mut g.s,
                &g.t,
                &mut g.x.events,
                body,
                Zone::Exile,
                Reason::Effect,
            )
            .unwrap();
        }
        while g.s.object(target).zone() != Zone::Battlefield {
            assert!(g.s.turn().number() < 5, "the cards never returned");
            g.decide();
            g.choose(Choice(0));
        }
        let returns = g.s.object(body).zone() == Zone::Battlefield;
        assert_eq!(returns, !moved_again, "exiled: {exiled}");
    }
}

#[test]
fn the_card_table_keeps_what_one_object_of_an_activation_cost_took() {
    use vellum_kernel::payable::keeps_paid_object;
    assert!(keeps_paid_object(&ALTAR.faces[0].abilities[0]));
    assert!(!keeps_paid_object(&Ability::crew(1)));
}
