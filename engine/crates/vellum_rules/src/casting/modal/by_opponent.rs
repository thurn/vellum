//! A mode that an opponent of the spell or ability's controller chooses: "An opponent chooses one"
//! ([`vellum_card::Ability::opponent_chooses_mode`]).
//!
//! The opponent chooses at the step where the controller would, so the mode is on the stack before
//! anybody can respond, and a copy keeps it. A spell comes here only once the game has found that
//! its caster can pay for it.
//!
//! Implements: CR 700.2e

use vellum_card::{ModeIx, ModePicks, Prompt, Purpose};
use vellum_kernel::UnsignedNumber as _;

use super::super::steps::top;
use crate::bitboard::Bitboard;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::{CastStep, Casting, State};
use crate::table::GameTable;

/// Has an opponent choose the mode of the spell or ability of `c`, where it says so and its modes are
/// next to be chosen. Its controller first says which opponent where there are several ([CR 700.2e]):
/// "If there is more than one other player who could make such a choice, the spell or ability's
/// controller decides which of those players will make the choice."
///
/// [CR 700.2e]: https://yawgatog.com/resources/magic-rules/#R7002e
#[inline]
pub(in crate::casting) fn hand_over<L: Layout>(s: &State<L>, t: &GameTable, c: &mut Casting<L>) {
    if matches!(c.step, CastStep::Modes(picks) if picks.is_empty())
        && (top(s).ability_in(t)).is_some_and(vellum_card::Ability::is_mode_chosen_by_opponent)
    {
        c.step = match s.opponents_of(c.player).sole() {
            Some(only) => CastStep::OpponentMode(only),
            None => CastStep::ModeChooser,
        };
    }
}

/// The question of which opponent chooses the mode.
#[cold]
#[inline(never)]
pub(in crate::casting) fn which<L: Layout>(
    s: &State<L>,
    c: &Casting<L>,
) -> Result<Decision<L>, Full> {
    let mut options: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for opponent in s.opponents_of(c.player).in_seat_order() {
        options.push(Opt::Player(opponent))?;
    }
    let entry = top(s);
    let about = (entry.object().or_else(|| entry.source()))
        .map_or(Bitboard::EMPTY, |object| Bitboard::single(object.slot));
    let prompt = Prompt::new(Purpose::ChoosePlayer);
    Ok(Decision::options(c.player, DecisionKind::ChooseObject, options, prompt).about(about))
}

/// The opponent that the caster chose now chooses the mode.
pub(in crate::casting) fn choose<L: Layout>(c: &mut Casting<L>, option: Option<Opt<L>>) {
    let Some(Opt::Player(opponent)) = option else {
        unreachable!("an opponent to choose the mode");
    };
    c.step = CastStep::OpponentMode(opponent);
}

/// Locks in the one mode that `chooser` chose, and has a spell remember who that was, whom its
/// instructions may name ([`vellum_card::Players::ModeChooser`]).
#[cold]
#[inline(never)]
pub(in crate::casting) fn answer<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    chooser: Seat,
    option: Option<Opt<L>>,
    x: bool,
) -> Result<CastStep<L>, Full> {
    let Some(Opt::Number(mode)) = option else {
        unreachable!("the mode an opponent chooses");
    };
    if let Some(spell) = top(s).spell() {
        super::super::targets::mode_chooser::remember(s, spell, chooser)?;
    }
    let picks = ModePicks::default().with(ModeIx::new(mode.to_u8_saturating()));
    super::finish_chosen_by(s, t, chooser, picks, x)
}
