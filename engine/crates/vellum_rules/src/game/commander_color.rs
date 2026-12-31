//! Choosing the color of a commander that asks for one before the game begins, as Clara Oswald does
//! ([`vellum_card::Ability::choose_commander_color`]).
//!
//! The players are asked in turn order from the starting player, once the companions are revealed
//! and before the opening hands are drawn. Only the colors that let the player's deck hold its
//! cards are offered ([`GameTable::commander_color_choices`]), and a single one is chosen without a
//! question. The kernel keeps the choice with the commander ([`State::chosen_commander_color`]).
//!
//! Implements: CR 105.4

use vellum_card::{ChosenKind, Colors, Prompt, Purpose};
use vellum_kernel::chosen::ChosenValue;

use crate::bitboard::Bitboard;
use crate::decision::{Decision, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::catalog;
use crate::layout::Layout;
use crate::replacement::event::{Event, Sink};
use crate::state::{Pending, State};
use crate::table::{Capability, GameTable};

use super::start;

/// Asks for the color of the next commander that needs one, or deals the opening hands once none
/// does.
///
/// See [CR 903.4b](https://yawgatog.com/resources/magic-rules/#R9034b): "If a commander has a static
/// ability that causes a player to choose its color before the game begins, that choice applies
/// during deck construction and throughout the game, even as the commander changes zones. That
/// choice affects the commander's color identity. The player reveals that choice as they put their
/// commander into the command zone before the game begins."
///
/// Companions are revealed first (see [CR 103.2]): "Perform the actions listed in 103.2a-e in order".
/// A restarted game and a subgame ask nothing, since they keep the choice.
///
/// [CR 103.2]: https://yawgatog.com/resources/magic-rules/#R1032
pub(crate) fn ask_or_deal<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    if t.can(Capability::ChoosesCommanderColor) {
        while let Some((player, slot)) = start::turn_order(s)
            .find_map(|player| Some((player, s.commander_without_color(t, player)?)))
        {
            let choices = t.commander_color_choices(player);
            if choices.0.count_ones() != 1 {
                s.ask(Pending::CommanderColor { slot });
                return Ok(());
            }
            choose(s, sink, player, slot, choices);
        }
    }
    super::before_shuffle::ask_or_deal(s, t, sink)
}

/// The question of which color the commander in `slot` is ([CR 105.4]): "If a player is asked to
/// choose a color, they must choose one of the five colors."
///
/// [CR 105.4]: https://yawgatog.com/resources/magic-rules/#R1054
#[cold]
#[inline(never)]
pub(crate) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Result<Decision<L>, Full> {
    let player = s.controller(slot);
    let choices = t.commander_color_choices(player);
    catalog::decision_among(
        t,
        player,
        ChosenKind::Color,
        Prompt::new(Purpose::Color),
        Bitboard::single(slot),
        |n| choices.0 & (1 << n) != 0,
    )
}

/// Records the answer about the commander in `slot`, then asks the next question or deals the
/// opening hands. A player leaving the game answers with `None`, and their commander, which leaves
/// too, takes the first color they could choose.
pub(crate) fn answer<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    option: Option<Opt<L>>,
) -> Result<(), Full> {
    let player = s.controller(slot);
    let color = if option.is_some() {
        let ChosenValue::Color(color) = catalog::value::<L>(ChosenKind::Color, option) else {
            unreachable!("a color among the colors offered")
        };
        color
    } else {
        Colors(t.commander_color_choices(player).0.isolate_lowest_one())
    };
    s.settle_question();
    choose(s, sink, player, slot, color);
    ask_or_deal(s, t, sink)
}

/// The commander in `slot` is `color`, which every player sees.
fn choose<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    player: Seat,
    slot: L::Slot,
    color: Colors,
) {
    s.choose_commander_color(slot, color);
    let value = ChosenValue::Color(color);
    sink.note(Event::ValueChosen { player, value });
}
