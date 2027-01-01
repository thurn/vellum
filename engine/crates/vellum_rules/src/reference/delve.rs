//! The reference for spells with delve in a game with cards that make mana in a graveyard: every
//! set of those cards that delve could exile, with as many of the other cards as the spell's
//! generic mana allows. [`reference_payment`] checks whether mana abilities, those of the cards
//! left in the graveyard among them, can pay the rest.
//!
//! Implements: none. Checks the payability of delve spells by brute force.

use crate::bitboard::Bitboard;
use crate::card::{Keywords, ManaCost};
use crate::casting;
use crate::ids::Seat;
use crate::invariants::{At, Violation};
use crate::layout::{Layout, Queue};
use crate::mana::Paying;
use crate::state::State;
use crate::table::{GameTable, is_graveyard_mana};

use super::{check, payment::reference_payment};

/// The most cards that make mana for the brute force to try every set of them: past it, the spell
/// is not checked.
const MOST: usize = 4;

/// Whether `player` can pay the mana cost of each card in their hand with delve, as the casting
/// steps say ([`casting::pays_with_delve`]), against [`reference_pays_with_delve`].
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face a reference cast pays for"
)]
pub(super) fn check_delve<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Result<(), Violation> {
    for &slot in s.hand_by_definition(player).iter() {
        let Some(def) = s.card_def(t, slot) else {
            continue;
        };
        for face in def.face_ixs() {
            let printed = def.face(face);
            let keywords = casting::payment_keywords::of(s, t, player, slot, printed);
            // Another part of the cost may need cards of the graveyard, and the symbols {2/W}
            // leave open how much of the cost is generic.
            if !keywords.contains(Keywords::DELVE)
                || keywords.intersects(Keywords::CONVOKE.union(Keywords::IMPROVISE))
                || !printed.additional_cost.is_empty()
                || printed.cost.hybrid.has_monocolored()
            {
                continue;
            }
            // X is announced before payment, as 0 here.
            let cost = ManaCost {
                x: 0,
                ..printed.cost
            };
            let paying = Paying::casting(s, t, slot, face).cast_by(s, t, player);
            let Some(expected) = reference_pays_with_delve(s, t, player, cost, paying) else {
                continue;
            };
            let Ok(Some(found)) = casting::pays_with_delve(s, t, player, slot, face, cost) else {
                continue;
            };
            check(
                found == expected,
                "the payment with delve disagrees with the reference",
                Some(At::Player(player)),
            )?;
        }
    }
    Ok(())
}

/// Whether `player` can pay `cost` for the spell `paying`, exiling cards from their graveyard for
/// its generic mana: `None` past [`MOST`] cards that make mana there, or where
/// [`reference_payment`] cannot say.
///
/// See [CR 702.66a](https://yawgatog.com/resources/magic-rules/#R70266a): "For each generic mana
/// in this spell's total cost, you may exile a card from your graveyard rather than pay that
/// mana."
fn reference_pays_with_delve<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost,
    paying: Paying<L>,
) -> Option<bool> {
    let (makers, others): (Vec<L::Slot>, Vec<L::Slot>) = (s.graveyard(player).iter())
        .partition(|&&slot| s.abilities(t, slot).any(|(_, a)| is_graveyard_mana(a)));
    if makers.len() > MOST {
        return None;
    }
    let generic = usize::from(cost.generic);
    let mut known = true;
    for exiled in 0u32..1 << makers.len() {
        let chosen: Bitboard<L::Slot> = (makers.iter().enumerate())
            .filter(|(i, _)| exiled & (1 << i) != 0)
            .map(|(_, &slot)| slot)
            .collect();
        // Every other card that is exiled only takes one mana off the cost.
        let delved = exiled.count_ones() as usize + others.len();
        let left = ManaCost {
            generic: u8::try_from(generic.saturating_sub(delved)).expect("no more than printed"),
            ..cost
        };
        match reference_payment(s, t, player, left, paying, chosen, &[]) {
            Some(true) => return Some(true),
            Some(false) => {}
            None => known = false,
        }
    }
    known.then_some(false)
}
