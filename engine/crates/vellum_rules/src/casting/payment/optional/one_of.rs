//! "You may discard a card or pay {2}" as an effect resolves: one question over two ways to pay.
//!
//! Implements: none. Pays one shape of the optional cost that the payment module declares.

use vellum_card::{Filter, ManaCost};
use vellum_kernel::Number as _;

use crate::actions::discard;
use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose, Stop};
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::filter::Evaluate as _;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue as _};
use crate::mana;
use crate::replacement::event::Event;
use crate::state::{Zone, ZoneKey};

/// The numbers the question gives its two ways.
const DISCARD: u8 = 0;
const PAY: u8 = 1;

/// `player` discards a card that `filter` accepts, pays `cost`, or does neither: they are asked
/// which ([`Purpose::MayPayEither`]), or to decline. A way is offered only where it can be paid,
/// and a player who can pay neither is not asked (see CR 118.3). After choosing to discard they
/// pick the card, and after choosing the mana they pay it, with no second question. The outcome
/// records whether they paid, for a following "if you do" or "when you do".
#[cold]
#[inline(never)]
pub(super) fn may_pay_either<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    filter: Filter,
    cost: ManaCost,
) -> Result<Outcome<L>, Stop> {
    let (game, resolution) = run.resolving();
    let words = resolution.words(game);
    let none = Bitboard::EMPTY;
    let hand = game.state.zone(ZoneKey::Of(player, Zone::Hand));
    let cards = filter.select(game.state, game.table, hand, player, &words);
    let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
    if !cards.is_empty() {
        list.push(Opt::Number(L::Count::from(DISCARD)))?;
    }
    if mana::payable(
        game.state,
        game.table,
        player,
        cost,
        none,
        mana::Paying::NOTHING,
    )? {
        list.push(Opt::Number(L::Count::from(PAY)))?;
    }
    if list.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    list.push(Opt::Done)?;
    let prompt = Prompt::new(Purpose::MayPayEither).cost(cost);
    let decision = Decision::options(player, DecisionKind::Mode, list, prompt);
    let answer = resolution.answer(game, &decision)?;
    let Some(Opt::Number(way)) = decision.candidates.option(answer) else {
        return Ok(Outcome::NOTHING);
    };
    if way.is_zero() {
        let card = resolution.described_by(filter, |resolution| {
            discard::choose_one_of(game, resolution, player, cards)
        })?;
        discard::discard_chosen(game, resolution, player, card)?;
    } else {
        super::super::pay(game, resolution, player, cost)?;
        game.sink.note(Event::ResolutionPayment {
            player,
            item: resolution.entry.clone(),
        });
    }
    Ok(Outcome {
        did: true,
        ..Outcome::NOTHING
    })
}
