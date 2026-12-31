//! "Choose a player. That player adds {G}{G}{G}." and "Choose a player. That player adds one mana
//! of any color they choose.", of a mana ability ([`Ability::mana_for_chosen_player`],
//! [`Ability::mana_of_any_color_for_chosen_player`]).
//!
//! Implements: none. Resolves the mana ability that `mana::outlet` has paid for.

use vellum_card::{Effect, Players};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::event::Event;

use crate::card::{Ability, Behavior, ManaColor, Words};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{PendingTrigger, State};
use crate::table::GameTable;

use super::{Run, resolve_mana};

/// The mana such an ability adds: what the ability says, or what another effect has made of that.
pub(crate) struct ManaGiven<L: Layout> {
    /// The player who adds it, where a payment has had the ability's controller choose them.
    pub(crate) to: Option<Seat>,
    /// Its kind, or `None` where the player who adds it is still to choose a color.
    pub(crate) color: Option<ManaColor>,
    pub(crate) amount: L::Mana,
}

/// Has the controller of `ability` choose a player, who chooses the color of the mana and adds it.
/// What `given` names is not asked. Returns the kind of mana added, or `None` where the game ended
/// before it was.
#[cold]
#[inline(never)]
pub(crate) fn mana_for_chosen<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    activation: PendingTrigger<L>,
    ability: &'static Ability,
    words: Words,
    given: &ManaGiven<L>,
) -> Result<Option<ManaColor>, Full> {
    let source = activation.of.source;
    let controller = activation.of.controller.seat();
    let words = Some(words);
    let mut added = None;
    resolve_mana(
        s,
        t,
        sink,
        activation,
        ability,
        words,
        given.color,
        |game, resolution| {
            let Behavior::Data(Effect::Sequence([choose, _])) = ability.body() else {
                unreachable!("`Ability::is_for_chosen_player` asks for these two instructions");
            };
            let mut run = Run::new(game, resolution);
            if let Some(player) = given.to {
                let value = ChosenValue::Player(player);
                let player = controller;
                run.game().sink.note(Event::ValueChosen { player, value });
                run.remember_chosen(value);
            } else {
                run.carry_out(choose)?;
            }
            for player in run.in_turn_order(Players::Chosen) {
                let color = match given.color {
                    Some(color) => color,
                    None => crate::mana::choose_color(&mut run, player, given.amount)?,
                };
                let game = run.game();
                let color = crate::mana::recolored(game.state, game.table, controller, color);
                crate::mana::add(game, player, source, color, given.amount)?;
                added = Some(color);
            }
            Ok(())
        },
    )?;
    Ok(added)
}
