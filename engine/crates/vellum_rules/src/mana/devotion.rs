//! Mana of one chosen color, as much of it as its player's devotion to that color
//! ([`vellum_card::Kinds::DevotionColor`]).
//!
//! Implements: none. The devotion itself is `interpret::scene`'s (see CR 700.5).

use crate::bitboard::Bitboard;
use crate::card::{Ability, ChosenKind, ManaColor};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::catalog;
use crate::layout::Layout;
use crate::replacement::answer;
use crate::replacement::event::Sink;
use crate::state::{ObjectRef, State};
use crate::table::GameTable;
use vellum_card::{Amount, Colors, Kinds, Players, Prompt, Purpose, Words};
use vellum_kernel::UnsignedNumber as _;
use vellum_kernel::chosen::ChosenValue;

/// `player`'s devotion to `color` as the board is now (see CR 700.5): "A player's devotion to
/// [color] is equal to the number of mana symbols of that color among the mana costs of
/// permanents that player controls." The player chose the color, so it is no word of a card's text
/// and no text change reads it otherwise.
#[cold]
#[inline(never)]
pub(super) fn to_color<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: ObjectRef<L>,
    player: Seat,
    color: ManaColor,
) -> Result<u64, Full> {
    let amount = Amount::Devotion {
        players: Players::You,
        colors: Colors(1 << color.index()),
    };
    let devotion =
        crate::interpret::mana_product_amount(s, t, source, player, amount, Words::NONE)?;
    Ok(devotion.to_u64())
}

/// The colors `player` has any devotion to, a bit each: choosing another adds no mana (see
/// CR 106.5), so it is not offered.
#[cold]
#[inline(never)]
pub(super) fn colors<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: ObjectRef<L>,
    player: Seat,
) -> Result<u8, Full> {
    let mut bits = 0;
    for color in ManaColor::ALL {
        if color != ManaColor::Colorless && to_color(s, t, source, player, color)? > 0 {
            bits |= 1 << color.index();
        }
    }
    Ok(bits)
}

/// Whether `a` makes mana of one color by devotion.
pub(super) fn is_one_color(a: &Ability) -> bool {
    (a.product().iter()).any(|term| term.kinds == Kinds::DevotionColor)
}

/// Asks `player` which color among `kinds` to add as they pay with the permanent in `slot`
/// (see CR 605.3a), and returns its bit. With one color nothing is asked.
#[cold]
#[inline(never)]
pub(super) fn ask<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    slot: L::Slot,
    kinds: u8,
) -> Result<u8, Full> {
    if kinds.count_ones() < 2 {
        return Ok(kinds);
    }
    let d = catalog::decision_among::<L>(
        t,
        player,
        ChosenKind::Color,
        Prompt::new(Purpose::ManaColor),
        Bitboard::single(slot),
        |n| {
            matches!(ChosenValue::<L>::of_number(ChosenKind::Color, n),
                Some(ChosenValue::Color(c)) if c.0 & kinds != 0)
        },
    )?;
    let choice = answer(s, sink, &d)?;
    let ChosenValue::Color(color) =
        catalog::value::<L>(ChosenKind::Color, d.candidates.option(choice))
    else {
        unreachable!("a color among a color's candidates");
    };
    Ok(color.0)
}

/// The most mana of one color that `player`'s devotion makes.
pub(super) fn most<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: ObjectRef<L>,
    player: Seat,
) -> Result<u64, Full> {
    let mut most = 0;
    for color in ManaColor::ALL {
        if color != ManaColor::Colorless {
            most = most.max(to_color(s, t, source, player, color)?);
        }
    }
    Ok(most)
}

/// The ways a payment may activate a term of [`vellum_card::Kinds::DevotionColor`]: one for each
/// color the player has a devotion to, as the kinds, amount and uniformity of one term.
#[cold]
#[inline(never)]
pub(super) fn alternatives<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Result<Vec<(u8, u64, bool)>, Full> {
    let (source, player) = (s.object_ref(slot), s.controller(slot));
    let mut out = Vec::new();
    for color in ManaColor::ALL {
        if color != ManaColor::Colorless {
            let amount = to_color(s, t, source, player, color)?;
            if amount > 0 {
                out.push((1 << color.index(), amount, true));
            }
        }
    }
    Ok(out)
}
