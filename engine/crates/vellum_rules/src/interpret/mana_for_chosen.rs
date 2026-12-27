//! "Choose a player. That player adds {G}{G}{G}.", of a mana ability
//! ([`Ability::mana_for_chosen_player`]).
//!
//! Implements: none. Resolves the mana ability that `mana::outlet` has paid for.

use vellum_card::{Effect, Players};

use crate::card::{Ability, Behavior, ManaColor, Words};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{PendingTrigger, State};
use crate::table::GameTable;

use super::{Run, resolve_mana};

/// Has the controller of `ability` choose a player, who adds the mana `made`: what the ability says,
/// or what another effect has made of that.
#[cold]
#[inline(never)]
pub(crate) fn mana_for_chosen<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    activation: PendingTrigger<L>,
    ability: &'static Ability,
    words: Words,
    (color, amount): (ManaColor, L::Mana),
) -> Result<(), Full> {
    let source = activation.of.source;
    let words = Some(words);
    resolve_mana(
        s,
        t,
        sink,
        activation,
        ability,
        words,
        Some(color),
        |game, resolution| {
            let Behavior::Data(Effect::Sequence([choose, _])) = ability.body() else {
                unreachable!("`Ability::is_for_chosen_player` asks for these two instructions");
            };
            let mut run = Run::new(game, resolution);
            run.carry_out(choose)?;
            for player in run.in_turn_order(Players::Chosen) {
                crate::mana::add(run.game(), player, source, color, amount)?;
            }
            Ok(())
        },
    )
}
