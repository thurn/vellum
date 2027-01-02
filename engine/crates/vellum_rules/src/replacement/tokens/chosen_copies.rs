//! Which permanent an effect may have tokens be copies of instead: the one it is attached to, or one
//! its controller chooses ([`Rewrite::FirstTokensAsChosenCopies`]).
//!
//! Implements: none. Applies the parent module's replacement rules to one kind of choice.

use vellum_card::prompt::{Place, Purpose};
use vellum_card::{Filter, Objects, Prompt};

use crate::bitboard::Bitboard;
use crate::card::Rewrite;
use crate::decision::{Candidates, Decision, DecisionKind, OPTIONS, Opt};
use crate::filter::Evaluate as _;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::{State, Zone};
use crate::table::GameTable;

/// The permanent that an effect offers copies of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(in crate::replacement) enum Source {
    /// The one it is attached to ([`Rewrite::MayCreateCopiesOf`]).
    Host,
    /// One the filter accepts that its controller chooses.
    Chosen(&'static Filter),
}

impl Source {
    /// The source of the copies that `rewrite` offers, if it offers any.
    pub(super) const fn of(rewrite: Rewrite) -> Option<Source> {
        if let Rewrite::MayCreateCopiesOf(Objects::AttachedTo) = rewrite {
            Some(Source::Host)
        } else if let Rewrite::FirstTokensAsChosenCopies(among) = rewrite {
            Some(Source::Chosen(among))
        } else {
            None
        }
    }

    /// The permanent whose copies the one in `slot` offers its controller now, or that one itself
    /// where they choose, which they do only on their own turn when there is something to choose.
    /// None if it offers nothing.
    pub(super) fn offered<L: Layout>(
        self,
        s: &State<L>,
        t: &GameTable,
        slot: L::Slot,
    ) -> Option<L::Slot> {
        match self {
            Source::Host => (s.object(slot).attached_to())
                .filter(|&host| s.object(host).zone() == Zone::Battlefield),
            Source::Chosen(among) => {
                let controller = s.controller(slot);
                (s.turn().active() == controller
                    && !selectable(s, t, controller, slot, among).is_empty())
                .then_some(slot)
            }
        }
    }
}

/// The permanents on the battlefield that `player` may choose for `this` to copy instead, among
/// those `among` accepts other than `this`.
fn selectable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    this: L::Slot,
    among: &Filter,
) -> Bitboard<L::Slot> {
    // The battlefield's list has no phased-out permanent (see CR 702.26b). One token of a stack is
    // another creature than the token beside it.
    let here: Bitboard<L::Slot> = (s.battlefield().iter().copied())
        .filter(|&p| p != this || s.multiplicity(p) > 1)
        .collect();
    crate::engine::collapse(s, among.select(s, t, here, player, &s.words_of(this)))
}

/// Asks `player` whether to apply the copy offer from `slot` with `source`, returning the
/// permanent to copy if accepted, or none if declined (see [CR 614.1a]): "Effects that use the
/// word 'instead' are replacement effects."
///
/// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
#[cold]
#[inline(never)]
pub(super) fn accept<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    slot: L::Slot,
    source: Source,
) -> Result<Option<L::Slot>, Full> {
    let Some(offered) = source.offered(game.state(), game.table(), slot) else {
        return Ok(None);
    };
    if let Source::Chosen(among) = source {
        return choose(game, player, offered, among);
    }
    let mut prompt = Prompt::new(Purpose::May);
    prompt.places = [Place::Battlefield, Place::Battlefield];
    let mut list = <L::Queue<Opt<L>, OPTIONS>>::default();
    for option in [Opt::Yes, Opt::No] {
        list.push(option)?;
    }
    let d = Decision::options(player, DecisionKind::YesNo, list, prompt)
        .about(Bitboard::single(offered));
    let answered = crate::replacement::answer(game.state, game.sink, &d)?;
    Ok((d.candidates.option(answered) == Some(Opt::Yes)).then_some(offered))
}

/// The permanent `among` accepts, other than `this` with the ability, that `player` chooses for the
/// tokens they would create to be copies of, or none if they decline or there is none to choose. It
/// is any player's and no target, since the ability doesn't say so (see [CR 115.10a]): "Just because
/// an object or player is being affected by a spell or ability doesn't make that object or player a
/// target of that spell or ability."
///
/// [CR 115.10a]: https://yawgatog.com/resources/magic-rules/#R11510a
#[cold]
#[inline(never)]
pub(super) fn choose<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    this: L::Slot,
    among: &Filter,
) -> Result<Option<L::Slot>, Full> {
    let offered = selectable(game.state(), game.table(), player, this, among);
    if offered.is_empty() {
        return Ok(None);
    }
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    options.push(Opt::Done)?;
    Candidates::<L>::extend_options(&mut options, offered, |out, p| out.push(Opt::Object(p)))?;
    let prompt = Prompt::new(Purpose::EnterAsCopy).most(1);
    let d = Decision::options(player, DecisionKind::ChooseUpTo, options, prompt)
        .about(Bitboard::single(this));
    let answered = crate::replacement::answer(game.state, game.sink, &d)?;
    Ok(match d.candidates.option(answered) {
        Some(Opt::Object(chosen)) => Some(chosen),
        _ => None,
    })
}
