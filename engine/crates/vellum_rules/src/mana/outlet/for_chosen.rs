//! The mana of "[Cost]: Choose a player. That player adds {G}{G}{G}."
//! ([`Ability::mana_for_chosen_player`]) or "... one mana of any color they choose."
//! ([`Ability::mana_of_any_color_for_chosen_player`]), once its cost is paid.
//!
//! Implements: none. Carries out one kind of outlet activation of CR 605.3b.

use crate::card::{Ability, CostAction, ManaColor, Words};
use crate::fixed::Full;
use crate::interpret::ManaGiven;
use crate::layout::{Layout, Number as _};
use crate::replacement::event::{EventKind, Sink};
use crate::state::{PendingTrigger, State};
use crate::table::GameTable;

use super::super::changes::{self, MatchingChanges, Product};
use super::super::resolved::Resolving;
use super::super::solver::lowest_kind;
use super::{Made, kinds};

/// Asks the controller of the ability for a player, and that player for a color where the ability
/// lets them choose it, unless `made` names both. Then adds that much mana to that player's pool.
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
    (made, amount): (Made, u64),
    changed: Option<(MatchingChanges<L::Slot>, Product)>,
    watched: Option<Box<Resolving<L>>>,
) -> Result<(), Full> {
    let source = activation.of.source.expect("a mana source");
    let player = activation.of.controller.seat();
    // Where the player is still to choose the color, it is asked for as the mana is added.
    let color = (made.to.is_some() || kinds(printed).is_power_of_two()).then_some(made.color);
    let (color, amount) = match changed.as_ref().map(|(_, product)| product) {
        None => (color, amount),
        Some(product) => {
            // Where the chosen player is still to name a color and every one of them is changed to
            // one, there is nothing to name.
            let kinds = kinds(printed);
            let own = match color {
                Some(color) => Some(product.own_color(color)),
                None if product.recolored != 0 && product.own_kinds(kinds).is_power_of_two() => {
                    Some(ManaColor::ALL[lowest_kind(product.own_kinds(kinds))])
                }
                None => None,
            };
            let (color, amount) = product.mana.map_or((own, amount), |mana| {
                (Some(ManaColor::ALL[lowest_kind(mana.colors)]), mana.amount)
            });
            let amount = (amount.checked_mul(product.multiplier.max(1))).ok_or(Full::here())?;
            (color, amount)
        }
    };
    crate::coverage::hit(printed);
    let added = L::Mana::try_from_u64(amount).ok_or(Full::here())?;
    let given = ManaGiven {
        to: made.to,
        color,
        amount: added,
    };
    let Some(color) =
        crate::interpret::mana_for_chosen(s, t, sink, activation, printed, words, &given)?
    else {
        // The game ended before anyone was asked.
        return Ok(());
    };
    if let Some((changes, _)) = changed {
        let extra = changes.add_for_single_color(color)?;
        changes::add_extra(s, sink, source, player, extra)?;
        changes::ask_any_color(s, source, player, changes.any_color)?;
    }
    if let Some(watched) = watched {
        watched.finish_with_total(s, t, sink, source, amount, 1 << color.index())?;
    }
    if printed.cost().does(CostAction::Tap) && t.listens_anywhere().hears(EventKind::TappedForMana)
    {
        let kinds = 1 << color.index();
        crate::stack::trigger::tapped_for_mana(s, t, source, player, kinds)?;
    }
    Ok(())
}
