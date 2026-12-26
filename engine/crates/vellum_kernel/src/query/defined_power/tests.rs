use vellum_card::definition::Shape;
use vellum_card::{
    Ability, Amount, CardDef, CounterKind, Face, Filter, LayerSpec, Modification, Objects, Players,
    Quality, Types, Words, Zone,
};

use crate::format::Format;
use crate::ids::Seat;
use crate::layout::Small;
use crate::profile::Profile;
use crate::state::State;
use crate::table::{CardTable, GameTable};

static HUGE_POWER: CardDef = CardDef {
    name: "Test Huge Power",
    shape: Shape::Single,
    faces: &[Face {
        name: "Test Huge Power",
        types: Types::CREATURE,
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[vellum_card::phrases::power_is(&Amount::Times(
                255,
                &Amount::Times(
                    255,
                    &Amount::Times(255, &Amount::Times(255, &Amount::Fixed(1))),
                ),
            ))],
        })],
        ..Face::EMPTY
    }],
    tokens: &[],
};
static TABLE: CardTable = CardTable::new(&[&HUGE_POWER]);

#[test]
fn large_defined_power_exceeds_i32_max() {
    let deck: &[(u8, &str)] = &[(60, "Test Huge Power")];
    let t = GameTable::new(Format::CONSTRUCTED, &TABLE, [deck, deck]).unwrap();
    let mut s = State::<Small>::new(&t, 1, Profile::EXACT).unwrap().widen();
    let slot = s.library(Seat::P0)[0];
    s.board().place(slot, Zone::Graveyard).unwrap();
    let expected = 255_i64.pow(4);
    assert!(expected > i64::from(i32::MAX));
    assert_eq!(s.power(&t, slot), expected);
}

/// Every kind of amount that a static ability may read. A definition is refused by the card
/// table or answered here: the amounts that pass the table are read without a panic for a card
/// off the battlefield.
#[test]
#[allow(clippy::too_many_lines, reason = "one line per amount")]
fn every_amount_the_table_admits_is_read_off_the_battlefield() {
    const fn hand(players: &'static Players) -> Objects {
        Objects::InZoneOf {
            zone: Zone::Hand,
            players,
            filter: Filter::Any,
        }
    }
    const fn all(zone: Zone) -> Objects {
        Objects::All {
            zone,
            filter: Filter::Any,
        }
    }
    static ALL_HANDS: Objects = all(Zone::Hand);
    static YOUR_HAND: Objects = hand(&Players::You);
    static OPPOSING_HANDS: Objects = hand(&Players::EachOpponent);
    static EVERY_HAND: Objects = hand(&Players::EachPlayer);
    static CHOSEN_HAND: Objects = hand(&Players::Chosen);
    static THEIR_HAND: Objects = hand(&Players::ThatPlayer);
    static CREATURES_IN_HAND: Objects = Objects::InZoneOf {
        zone: Zone::Hand,
        players: &Players::You,
        filter: Filter::Types(Types::CREATURE),
    };
    static PERMANENTS: Objects = all(Zone::Battlefield);
    static LIBRARIES: Objects = all(Zone::Library);
    static GRAVEYARDS: Objects = all(Zone::Graveyard);
    static EVERY_GRAVEYARD: Objects = Objects::InZoneOf {
        zone: Zone::Graveyard,
        players: &Players::EachPlayer,
        filter: Filter::Any,
    };
    static EXILED: Objects = all(Zone::Exile);
    static OWNED_IN_EXILE: Objects = Objects::All {
        zone: Zone::Exile,
        filter: Filter::Owned(&Players::You),
    };
    static OTHERS: Objects = Objects::Other(&PERMANENTS);
    static CARDS: Amount = Amount::Count(&YOUR_HAND);
    static SPEED: Amount = Amount::Speed(Players::You);
    static COUNTERS: Amount = Amount::Counters(Objects::This, CounterKind::PlusOne);
    // The cards each amount counts at the start of a game, when both players hold seven
    // cards; `None` for an amount the table refuses.
    let amounts = [
        (Amount::Count(&YOUR_HAND), Some(7)),
        (Amount::Count(&OPPOSING_HANDS), Some(7)),
        (Amount::Count(&EVERY_HAND), Some(14)),
        (Amount::Count(&ALL_HANDS), Some(14)),
        // A card off the battlefield has chosen no player.
        (Amount::Count(&CHOSEN_HAND), Some(0)),
        (Amount::Times(2, &CARDS), Some(14)),
        (Amount::Plus(1, &CARDS), Some(8)),
        (Amount::Sum(&CARDS, &CARDS), Some(14)),
        (Amount::AtMost(5, &CARDS), Some(5)),
        (Amount::DividedBy { of: &CARDS, by: 2 }, Some(3)),
        (
            Amount::Half {
                of: &CARDS,
                round_up: true,
            },
            Some(4),
        ),
        (Amount::Count(&PERMANENTS), Some(0)),
        (Amount::Count(&GRAVEYARDS), Some(0)),
        (Amount::Count(&EVERY_GRAVEYARD), Some(0)),
        (Amount::CardTypesAmong(&EVERY_GRAVEYARD), Some(0)),
        (Amount::Count(&OWNED_IN_EXILE), Some(0)),
        (Amount::CardTypesAmong(&GRAVEYARDS), Some(0)),
        (Amount::Distinct(Quality::Color, &PERMANENTS), Some(0)),
        (Amount::Distinct(Quality::Color, &OTHERS), Some(0)),
        (
            Amount::Distinct(Quality::BasicLandType, &PERMANENTS),
            Some(0),
        ),
        (Amount::Distinct(Quality::Name, &PERMANENTS), Some(0)),
        (Amount::Life(Players::You), Some(20)),
        // A card off the battlefield has exiled none.
        (Amount::Count(&Objects::ExiledWithThis), Some(0)),
        (Amount::Party(Players::You), Some(0)),
        (Amount::Party(Players::EachOpponent), None),
        (Amount::Count(&THEIR_HAND), None),
        (Amount::Count(&CREATURES_IN_HAND), None),
        (Amount::Count(&LIBRARIES), None),
        (Amount::Count(&EXILED), None),
        (Amount::Life(Players::EachOpponent), None),
        (Amount::Power(Objects::This), None),
        // The layers read these two on a permanent, and nothing reads them elsewhere.
        (Amount::Speed(Players::You), None),
        (Amount::AllCounters(&Objects::AttachedTo), None),
        (Amount::Times(2, &SPEED), None),
        (Amount::Counters(Objects::This, CounterKind::PlusOne), None),
        (Amount::Sum(&CARDS, &COUNTERS), None),
    ];
    let deck: &[(u8, &str)] = &[(60, "Test Huge Power")];
    let t = GameTable::new(Format::CONSTRUCTED, &TABLE, [deck, deck]).unwrap();
    let mut s = State::<Small>::new(&t, 1, Profile::EXACT).unwrap().widen();
    for seat in [Seat::P0, Seat::P1] {
        for _ in 0..7 {
            let card = s.library(seat)[0];
            s.board().place(card, Zone::Hand).unwrap();
        }
    }
    let slot = s.library(Seat::P0)[0];
    for (amount, expected) in amounts {
        let amount: &'static Amount = Box::leak(Box::new(amount));
        let parts: &'static [Modification] =
            Box::leak(Box::new([vellum_card::phrases::power_is(amount)]));
        let applied = crate::static_ability::applied(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: parts,
        });
        let refused = expected
            .is_none()
            .then_some(crate::static_ability::Unapplied::Amount);
        assert_eq!(applied.err(), refused, "{amount:?}");
        if let Some(expected) = expected {
            let read = s.defined(&t, slot, amount, Some(Seat::P0), &Words::default());
            assert_eq!(read, expected, "{amount:?}");
        }
    }
}
