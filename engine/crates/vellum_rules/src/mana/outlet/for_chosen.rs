//! The mana of "[Cost]: Choose a player. That player adds {G}{G}{G}."
//! ([`Ability::mana_for_chosen_player`]), once its cost is paid.
//!
//! Implements: none. Carries out one kind of outlet activation of CR 605.3b.

use crate::card::{Ability, CostAction, ManaColor, Words};
use crate::fixed::Full;
use crate::layout::{Layout, Number as _};
use crate::replacement::event::{EventKind, Sink};
use crate::state::{PendingTrigger, State};
use crate::table::GameTable;

use super::super::changes::{self, MatchingChanges, Product};
use super::super::resolved::Resolving;
use super::super::solver::lowest_kind;

/// Asks the controller of the ability for a player, and adds the mana `made`, of one kind and how
/// much of it, to that player's pool.
///
/// An effect that has a permanent tapped for mana produce more or other mana changes what the
/// chosen player adds (see [CR 106.12b]): it "modifies the mana production event while such an
/// ability is resolving and producing mana". What such an effect adds besides goes to the player
/// who tapped the permanent, as for any other tap.
///
/// [CR 106.12b]: https://yawgatog.com/resources/magic-rules/#R10612b
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn add<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    activation: PendingTrigger<L>,
    printed: &'static Ability,
    words: Words,
    (color, amount): (ManaColor, u64),
    changed: Option<(MatchingChanges<L::Slot>, Product)>,
    watched: Option<Box<Resolving<L>>>,
) -> Result<(), Full> {
    let source = activation.of.source.expect("a mana source");
    let player = activation.of.controller.seat();
    let (color, amount) = match changed.as_ref().map(|(_, product)| product) {
        None => (color, amount),
        Some(product) => {
            let (color, amount) = product.mana.map_or((color, amount), |mana| {
                (
                    ManaColor::ALL[lowest_kind(mana.colors)],
                    u64::from(mana.amount),
                )
            });
            let amount = (amount.checked_mul(product.multiplier.max(1))).ok_or(Full::here())?;
            (color, amount)
        }
    };
    crate::coverage::hit(printed);
    let added = L::Mana::try_from_u64(amount).ok_or(Full::here())?;
    crate::interpret::mana_for_chosen(s, t, sink, activation, printed, words, (color, added))?;
    if let Some((changes, _)) = changed {
        let extra = changes.add_for_single_color(color)?;
        changes::add_extra(s, sink, source, player, extra)?;
        changes::ask_any_color(s, source, player, changes.any_color)?;
    }
    if let Some(watched) = watched {
        watched.finish_with_total(s, t, source, amount, 1 << color.index())?;
    }
    if printed.cost().does(CostAction::Tap) && t.listens_anywhere().hears(EventKind::TappedForMana)
    {
        crate::stack::trigger::tapped_for_mana(s, t, source, player)?;
    }
    Ok(())
}
