use vellum_card::definition::Shape;
use vellum_card::{
    Ability, Amount, CardDef, Colors, Comparison, Condition, CounterKind, Face, Filter, LayerSpec,
    Modification, Objects, Players, Quality, Types, Words, Zone,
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
    const fn symbols_of(objects: Objects) -> Amount {
        let colors = Colors::GREEN;
        Amount::ManaSymbols { objects, colors }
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
    static YOUR_GRAVEYARD: Objects = Objects::InZoneOf {
        zone: Zone::Graveyard,
        players: &Players::You,
        filter: Filter::Any,
    };
    static SEVEN_IN_GRAVEYARD: Condition = Condition::Compare(
        Amount::Count(&YOUR_GRAVEYARD),
        Comparison::AtLeast,
        Amount::Fixed(7),
    );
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
        (Amount::Most(Players::EachOpponent, &CARDS), Some(7)),
        (Amount::Most(Players::EachPlayer, &CARDS), None),
        // "The number of graveyards with ...", which only a change by an amount reads.
        (
            Amount::PlayersWho(Players::EachPlayer, &SEVEN_IN_GRAVEYARD),
            None,
        ),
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
        (
            Amount::PlayerCounters(Players::You, CounterKind::Experience),
            Some(2),
        ),
        (
            Amount::PlayerCounters(Players::EachOpponent, CounterKind::Experience),
            Some(3),
        ),
        (
            Amount::PlayerCounters(Players::EachPlayer, CounterKind::Experience),
            None,
        ),
        // A card off the battlefield has exiled none.
        (Amount::Count(&Objects::ExiledWithThis), Some(0)),
        (Amount::ManaValue(Objects::ExiledWithThis), Some(0)),
        // Nor does it remember what created it.
        (
            Amount::Counters(Objects::Creator, CounterKind::Slime),
            Some(0),
        ),
        (Amount::ManaValue(PERMANENTS), Some(0)),
        (Amount::ManaValue(OTHERS), Some(0)),
        (Amount::ManaValue(YOUR_HAND), None),
        (Amount::Party(Players::You), Some(0)),
        (Amount::Party(Players::EachOpponent), None),
        (symbols_of(PERMANENTS), Some(0)),
        (symbols_of(OTHERS), Some(0)),
        (symbols_of(EVERY_GRAVEYARD), Some(0)),
        (symbols_of(Objects::Those), None),
        (symbols_of(Objects::This), None),
        (symbols_of(YOUR_HAND), None),
        (Amount::Count(&THEIR_HAND), None),
        (Amount::Count(&CREATURES_IN_HAND), None),
        (Amount::Count(&LIBRARIES), None),
        (Amount::Count(&EXILED), None),
        (Amount::Life(Players::EachOpponent), None),
        (Amount::Power(Objects::This), None),
        // The layers read these on a permanent, and nothing reads them elsewhere.
        (Amount::Speed(Players::You), None),
        (Amount::ManaValue(Objects::This), None),
        (Amount::AllCounters(&Objects::AttachedTo), None),
        (Amount::ColorsOf(Objects::AttachedTo), None),
        (Amount::Times(2, &SPEED), None),
        (Amount::PlayerCount(Players::EachOpponent), None),
        (
            Amount::Counters(Objects::This, CounterKind::PlusOne),
            Some(0),
        ),
        (Amount::Sum(&CARDS, &COUNTERS), Some(7)),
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
    for (seat, count) in [(Seat::P0, 2), (Seat::P1, 3)] {
        s.add_player_counters(seat, CounterKind::Experience, count)
            .unwrap();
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

/// The power a card would have as a spell leaves the card itself out of the hand, the graveyard or
/// the exile it is still in, and out of the card types there.
#[test]
fn a_spells_power_does_not_count_its_own_card_where_it_was() {
    const HAND: Amount = Amount::Count(&Objects::InZoneOf {
        zone: Zone::Hand,
        players: &Players::You,
        filter: Filter::Any,
    });
    const BURIED: Amount = Amount::Count(&Objects::All {
        zone: Zone::Graveyard,
        filter: Filter::Types(Types::CREATURE),
    });
    const KINDS: Amount = Amount::Distinct(
        Quality::CardType,
        &Objects::All {
            zone: Zone::Graveyard,
            filter: Filter::Any,
        },
    );
    const EXILED: Amount = Amount::Count(&Objects::All {
        zone: Zone::Exile,
        filter: Filter::Owned(&Players::You),
    });
    // The amount that is the power, the zone, how many copies are there, the power there and the
    // power as a spell cast from there.
    let cases: [(&'static Amount, Zone, usize, i64, i64); 7] = [
        (&HAND, Zone::Hand, 3, 3, 2),
        (&HAND, Zone::Graveyard, 3, 0, 0),
        (&Amount::Times(2, &HAND), Zone::Hand, 3, 6, 4),
        (&BURIED, Zone::Graveyard, 3, 3, 2),
        (&KINDS, Zone::Graveyard, 3, 1, 1),
        (&KINDS, Zone::Graveyard, 1, 1, 0),
        (&EXILED, Zone::Exile, 3, 3, 2),
    ];
    for (amount, zone, copies, there, as_spell) in cases {
        let card = creature_with_power(amount);
        let table: &'static CardTable =
            Box::leak(Box::new(CardTable::new(Box::leak(Box::new([card])))));
        let deck: &[(u8, &str)] = &[(60, card.name)];
        let t = GameTable::new(Format::CONSTRUCTED, table, [deck, deck]).unwrap();
        let mut s = State::<Small>::new(&t, 1, Profile::EXACT).unwrap().widen();
        let mut slot = s.library(Seat::P0)[0];
        for _ in 0..copies {
            slot = s.library(Seat::P0)[0];
            s.board().place(slot, zone).unwrap();
        }
        assert_eq!(s.power(&t, slot), there, "{amount:?} in {zone:?}");
        let cast = s
            .spell_power_toughness(&t, Seat::P0, slot, vellum_card::FaceIx::FRONT)
            .0;
        assert_eq!(cast, as_spell, "{amount:?} cast from {zone:?}");
    }
}

/// A creature card whose power is equal to `amount`.
fn creature_with_power(amount: &'static Amount) -> &'static CardDef {
    let modifications: &'static [Modification] =
        Box::leak(Box::new([vellum_card::phrases::power_is(amount)]));
    let spec: &'static LayerSpec = Box::leak(Box::new(LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications,
    }));
    let abilities: &'static [Ability] = Box::leak(Box::new([Ability::static_ability(spec)]));
    let face = Face {
        name: "Test Defined Power",
        types: Types::CREATURE,
        abilities,
        ..Face::EMPTY
    };
    Box::leak(Box::new(CardDef {
        name: "Test Defined Power",
        shape: Shape::Single,
        faces: Box::leak(Box::new([face])),
        tokens: &[],
    }))
}

/// "Half the highest life total among your opponents, rounded up" reads the opponents of the
/// card's owner alone, and a life total below zero gives a size below zero (see CR 107.1b).
#[test]
fn half_the_highest_life_among_opponents_may_be_negative() {
    static HIGHEST: Amount = Amount::Most(Players::EachOpponent, &Amount::Life(Players::You));
    let half = |round_up| Amount::Half {
        of: &HIGHEST,
        round_up,
    };
    let deck: &[(u8, &str)] = &[(60, "Test Huge Power")];
    let t = GameTable::new(Format::CONSTRUCTED, &TABLE, [deck, deck]).unwrap();
    let mut s = State::<Small>::new(&t, 1, Profile::EXACT).unwrap().widen();
    for (life, up, down) in [(13, 7, 6), (12, 6, 6), (-3, -1, -2)] {
        s.board().set_life(Seat::P1, life.into());
        assert_eq!(s.signed_definition(&half(true), Some(Seat::P0)), Some(up));
        assert_eq!(
            s.signed_definition(&half(false), Some(Seat::P0)),
            Some(down)
        );
    }
    // The other player's opponent still has 20 life.
    assert_eq!(s.signed_definition(&half(true), Some(Seat::P1)), Some(10));
}

/// "Your life total minus the life total of an opponent with the most life" changes with either
/// player's life total and may be negative, each player reading their own (see CR 107.1b).
#[test]
fn your_life_minus_the_highest_among_opponents_may_be_negative() {
    const LEAD: Amount = Amount::Difference(
        &Amount::Life(Players::You),
        &Amount::Most(Players::EachOpponent, &Amount::Life(Players::You)),
    );
    let card = creature_with_power(&LEAD);
    let table: &'static CardTable =
        Box::leak(Box::new(CardTable::new(Box::leak(Box::new([card])))));
    let deck: &[(u8, &str)] = &[(60, card.name)];
    let t = GameTable::new(Format::CONSTRUCTED, table, [deck, deck]).unwrap();
    let mut s = State::<Small>::new(&t, 1, Profile::EXACT).unwrap().widen();
    let mine = s.library(Seat::P0)[0];
    s.board().place(mine, Zone::Graveyard).unwrap();
    for (yours, theirs, power) in [(20, 20, 0), (27, 20, 7), (15, 20, -5), (15, -3, 18)] {
        s.board().set_life(Seat::P0, yours.into());
        s.board().set_life(Seat::P1, theirs.into());
        assert_eq!(s.power(&t, mine), power, "{yours} life against {theirs}");
        assert_eq!(
            s.signed_definition(&LEAD, Some(Seat::P1)),
            Some(-power),
            "the other player reads the difference the other way round"
        );
    }
}

/// A characteristic-defining ability that reads its own counters (`Amount::Counters(Objects::This,
/// _)`) gives 0 where the card has none, and the counters it has in exile.
#[test]
fn defined_power_reads_own_counters_off_the_battlefield() {
    const TIME: Amount = Amount::Counters(Objects::This, CounterKind::Time);
    let card = creature_with_power(&TIME);
    let table: &'static CardTable =
        Box::leak(Box::new(CardTable::new(Box::leak(Box::new([card])))));
    let deck: &[(u8, &str)] = &[(60, card.name)];
    let t = GameTable::new(Format::CONSTRUCTED, table, [deck, deck]).unwrap();
    let mut s = State::<Small>::new(&t, 1, Profile::EXACT).unwrap().widen();
    let slot = s.library(Seat::P0)[0];
    assert_eq!(s.power(&t, slot), 0);
    s.board().place(slot, Zone::Exile).unwrap();
    assert_eq!(s.power(&t, slot), 0);
    let exiled = s.current(s.object_ref(slot)).unwrap();
    s.add_counters(exiled, CounterKind::Time, 3, false).unwrap();
    assert_eq!(s.power(&t, slot), 3);
}
