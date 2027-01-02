//! The cards in a graveyard that a payment may exile for mana, as sources with a price.
//!
//! Implements: none. Finds for `mana::rich` the sources `mana::graveyard` activates.

use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

use super::super::firsts::FirstUse;
use super::super::limits::ExhaustUse;
use super::super::remembered::Paying;
use super::super::toll::Toll;
use super::super::{graveyard, max_extras, priority};
use super::{EvaluatedTerm, Extra, RichActivation};

/// Adds to `extras` each card in `player`'s graveyard, but those in `exclude` and those that
/// `paying` spares, whose mana ability exiles it from there for a mana price
/// ([`crate::table::is_graveyard_mana`]): one extra for the copies of one card. They are read in
/// the graveyard's order, never by slot, which the game's randomness chose.
#[cold]
#[inline(never)]
pub(in crate::mana) fn collect_graveyard<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
    extras: &mut Vec<Extra<L>>,
) -> Result<(), Full> {
    // A payment that only some mana may make takes the mana of permanents alone.
    if paying.refuses_sources() {
        return Ok(());
    }
    let kept = exclude | paying.spared_cards();
    for &slot in s.graveyard(player) {
        if kept.contains(slot) {
            continue;
        }
        let Some((ability, a)) = graveyard::ability_of(s, t, player, slot) else {
            continue;
        };
        let made = a.produces();
        let mut terms = [EvaluatedTerm::default(); 8];
        terms[0] = EvaluatedTerm {
            kinds: super::super::changes::recolored_kinds(s, t, player, made.colors),
            amount: made.amount.into(),
            uniform: made.amount > 1 && !made.colors.is_power_of_two(),
        };
        let activation = RichActivation {
            ability: Some(ability),
            original_kind: 0,
            replacement: None,
            price: priority::mana_price(
                s,
                t,
                player,
                slot,
                ability,
                a,
                0,
                crate::continuous::ability_cost::Begins::Later,
            ),
            terms,
            own_term_count: 1,
            term_count: 1,
            type_produced: 0u8.into(),
            consumed: true,
            untaps: false,
            restricted: false,
            rider: false,
            reserved: [0; crate::mana::KINDS],
            colored: false,
            conditional: false,
            limited: false,
            exerts: false,
            exhaust: ExhaustUse::None,
            // A card in a graveyard is not "an artifact", which is a permanent (see CR 109.2).
            first: FirstUse::None,
            removes: None,
            puts: None,
            counted: false,
            counts_others: false,
            doubles_unspent: 0,
            doubles_multiplier: 1,
            number: 0,
            spare: 0,
            fewer: false,
            x: 0,
            toll: Toll::NONE,
            damage: 0,
        };
        let key = s.definition(slot).key();
        let same = |e: &&mut Extra<L>| {
            e.least == key && e.count < u8::MAX && e.activations.as_slice() == [activation]
        };
        if let Some(existing) = extras.iter_mut().find(same) {
            existing.members.insert(slot);
            existing.count += 1;
            continue;
        }
        if extras.len() >= max_extras::<L>() {
            return Err(Full::here());
        }
        extras.push(Extra {
            members: Bitboard::single(slot),
            count: 1,
            most: made.amount.into(),
            free: std::cell::OnceCell::new(),
            outcomes: std::cell::OnceCell::new(),
            least: key,
            activations: vec![activation],
            repeats: false,
            unlimited: false,
            bound: false,
            ordered: false,
        });
    }
    Ok(())
}

/// The most mana that the cards in `player`'s graveyard make there, each once.
#[cold]
#[inline(never)]
pub(super) fn most_made<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> u64 {
    (s.graveyard(player).iter())
        .filter_map(|&slot| graveyard::ability_of(s, t, player, slot))
        .fold(0, |most, (_, a)| {
            most.saturating_add(u64::from(a.produces().amount))
        })
}
