//! Payments beside many lands that each make one of two colors, as every land does under Urborg,
//! Tomb of Yawgmoth, and a few mana abilities with a price. The ways to choose lands and colors
//! for a payment grow exponentially with the lands.

use super::{
    Ability, CardDef, CardTable, Face, ManaColor, ManaCost, Profile, TEST_COFFERS,
    TEST_FILTER_GATE, TEST_SWAMP, Types, Zone, mana,
};
use crate::facade::bitboard::Bitboard;
use crate::facade::card::ManaSet;
use crate::facade::replacement::event::Sink;
use vellum_kernel::format::Format;

macro_rules! black_or {
    ($($land:ident $name:literal $color:ident),* $(,)?) => {
        $(static $land: CardDef = vellum_card::definition::card(
            $name,
            &[Face {
                types: Types::LAND,
                abilities: &[Ability::tap_for_mana(ManaSet {
                    colors: 1 << ManaColor::Black as u8 | 1 << ManaColor::$color as u8,
                    amount: 1,
                })],
                ..Face::EMPTY
            }],
        );)*
    };
}

black_or! {
    WHITE "Test Black White Land" White,
    BLUE "Test Black Blue Land" Blue,
    RED "Test Black Red Land" Red,
    GREEN "Test Black Green Land" Green,
    COLORLESS "Test Black Colorless Land" Colorless,
}

/// A search that tried every choice of lands and colors for every set of priced activations took
/// over 40 seconds here. It stops once it has weighed enough payments beside a plan it can
/// offer, and each plan it offers pays the cost.
#[test]
fn plans_beside_many_two_color_lands_and_priced_abilities_are_listed() {
    static CARDS: CardTable = CardTable::new(&[
        &WHITE,
        &BLUE,
        &RED,
        &GREEN,
        &COLORLESS,
        &TEST_SWAMP,
        &TEST_FILTER_GATE,
        &TEST_COFFERS,
    ]);
    let board = &[
        (4, WHITE.name),
        (4, BLUE.name),
        (4, RED.name),
        (4, GREEN.name),
        (4, COLORLESS.name),
        (3, TEST_SWAMP.name),
        (2, TEST_FILTER_GATE.name),
        (2, TEST_COFFERS.name),
    ];
    let t = crate::facade::GameTable::new(Format::CONSTRUCTED, &CARDS, [board, board]).unwrap();
    let mut s = crate::facade::State::new(&t, 1, Profile::EXACT).unwrap();
    super::super::begin(&t, &mut s);
    let p = s.turn().starting_player();
    for slot in s
        .hand_by_definition(p)
        .iter()
        .chain(s.library(p))
        .copied()
        .collect::<Vec<_>>()
    {
        s.board().place(slot, Zone::Battlefield).unwrap();
    }
    crate::facade::continuous::layers::refresh(&mut s, &t, &mut Sink::off()).unwrap();
    for cost in [
        ManaCost::generic(4),
        ManaCost::new(1, [2, 0, 0, 0, 0, 0]),
        ManaCost::new(2, [1, 1, 0, 0, 0, 0]),
        ManaCost::new(3, [1, 1, 1, 1, 0, 0]),
    ] {
        let plans = mana::plans(
            &s,
            &t,
            &mut Sink::off(),
            p,
            cost,
            Bitboard::EMPTY,
            false,
            mana::Paying::NOTHING,
        )
        .unwrap();
        assert!(!plans.is_empty(), "{cost:?}");
        for plan in plans.iter() {
            let mut paid = s;
            mana::pay(
                &mut paid,
                &t,
                &mut Sink::off(),
                p,
                cost,
                Bitboard::EMPTY,
                plan,
                mana::Paying::NOTHING,
            )
            .unwrap();
            assert_eq!(paid.player(p).mana().amounts(), plan.left, "{cost:?}");
        }
    }
}
