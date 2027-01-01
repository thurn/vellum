//! "Create a token that's a copy of one of them"
//! ([`vellum_card::ChoiceEffect::CreateCopyOfOne`]).
//!
//! Implements: none. Creates tokens under the rules its parent module declares.

use vellum_card::{Arrival, Objects, Players, Prompt, Purpose};
use vellum_kernel::memos::Inherited;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::{Kinds, add_kind, as_copied, create_for, inherited};
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::decision::{Candidates, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue};

/// The controller chooses one of the permanents `among` names (see CR 608.2d) and creates a token
/// that's a copy of it (see CR 707.2). A permanent still on the battlefield is offered as it lies
/// there. One that has left is offered by its place among those that have, counted from 1
/// ([`State::departed_entrants`](crate::state::State::departed_entrants)), because its slot may
/// hold a hidden card or another object now (see CR 400.7), and is copied as it last was (see
/// CR 608.2h). A sole candidate is copied without a question.
#[cold]
#[inline(never)]
pub(crate) fn create_copy_of_one<L: Layout>(
    run: &mut Run<'_, '_, L>,
    among: Objects,
) -> Result<Outcome<L>, Stop> {
    let present = crate::engine::collapse(run.state(), run.permanents(among).slots());
    let departed: Vec<_> = (run.scene().departed_entrants())
        .map(|(what, x, _)| (what, Inherited::x(x)))
        .collect();
    if present.is_empty() && departed.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let mut options: L::Queue<Opt<L>, OPTIONS> = Default::default();
    Candidates::<L>::extend_options(&mut options, present, |list, slot| {
        list.push(Opt::Object(slot))
    })?;
    for place in 1..=departed.len() {
        let number = L::Count::try_from_usize(place).ok_or_else(Full::here)?;
        options.push(Opt::Number(number))?;
    }
    let you = run.you();
    let (game, resolution) = run.resolving();
    let chosen = choices::option(
        game,
        resolution,
        you,
        DecisionKind::ChooseObject,
        options.iter().copied(),
        Prompt::new(Purpose::Choose).most(1),
        Bitboard::EMPTY,
    )?;
    let table = run.game().table;
    let (what, remembered) = if let Opt::Number(place) = chosen {
        departed[place.to_usize() - 1]
    } else if let Opt::Object(slot) = chosen {
        (
            run.state().copiable_to_copy(slot),
            run.state().inherited(table, slot),
        )
    } else {
        unreachable!("only the permanents were offered");
    };
    let mut kinds = Kinds::<L>::default();
    let kept = inherited(table, what, remembered);
    add_kind(&mut kinds, as_copied(table, what), L::Count::ONE, kept)?;
    let who = run.scene().players(Players::You);
    let created = create_for(run, who, kinds.as_slice(), Arrival::NONE)?;
    Ok(super::created(run, created)?)
}
