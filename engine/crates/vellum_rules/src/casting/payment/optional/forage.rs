//! "You may forage" as an effect resolves (see CR 118.12).
//!
//! Implements: CR 701.61
//!
//! [CR 701.61a](https://yawgatog.com/resources/magic-rules/#R70161a): "To forage means “Exile
//! three cards from your graveyard or sacrifice a Food.”"

use vellum_card::{Chosen, Cost, CostAction, CostPart, Measure, Words};
use vellum_kernel::Number as _;

use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose, Stop};
use crate::continuous::rule_change;
use crate::continuous::rule_change::cant_be_sacrificed;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::filter::Evaluate as _;
use crate::ids::Seat;
use crate::interpret::choices;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue as _};
use crate::state::{State, Zone, ZoneKey};
use crate::table::GameTable;

/// Forage's two ways, in the order its questions number them: the action, what it takes, and
/// how many.
fn ways() -> [(CostAction, Chosen, u8); 2] {
    [Cost::FORAGE_EXILE, Cost::FORAGE_SACRIFICE].map(|way| {
        let CostPart::Chosen(action, chosen) = way.parts()[0] else {
            unreachable!("forage exiles or sacrifices chosen objects");
        };
        let Measure::Count(n) = chosen.measure else {
            unreachable!("forage takes a number of objects");
        };
        (action, chosen, n)
    })
}

/// What `player` could forage with: the cards of their graveyard, then the Foods they control
/// that can be sacrificed, each filter read through `words`. A way that takes more objects than
/// there are can't be paid.
#[cold]
#[inline(never)]
pub fn forage_objects<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    words: &Words,
) -> [Bitboard<L::Slot>; 2] {
    ways().map(|(_, chosen, _)| {
        if chosen.zone == Zone::Graveyard {
            s.zone(ZoneKey::Of(player, Zone::Graveyard))
                .filter(|slot| s.card_behind(slot).is_some())
        } else {
            (s.battlefield().iter().copied())
                .filter(|&slot| {
                    s.controller(slot) == player
                        && !cant_be_sacrificed(s, t, slot)
                        && chosen.filter.matches(s, t, slot, player, words)
                })
                .collect()
        }
    })
}

/// `player` forages or does not: they are asked which of the two ways to pay
/// ([`Purpose::Forage`]), or to decline, then pick the cards or the Food one at a time, and
/// those are exiled or sacrificed together. A way is offered only where it can be paid, and a
/// player who can pay neither is not asked (see CR 118.3). The outcome records whether they
/// foraged, for a following "if you do" or "when you do".
#[cold]
#[inline(never)]
pub(super) fn may_forage<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
) -> Result<Outcome<L>, Stop> {
    let kept = rule_change::cant_cause_sacrifice(run.state(), run.scene().t, player, run.you());
    let (game, resolution) = run.resolving();
    let words = resolution.words(game);
    let ways = ways();
    let mut able = forage_objects(game.state, game.table, player, &words);
    for (&(action, ..), objects) in ways.iter().zip(&mut able) {
        if action != CostAction::Sacrifice {
            continue;
        }
        *objects = if kept {
            Bitboard::EMPTY
        } else {
            rule_change::without_protected_tokens(
                game.state,
                game.table,
                &resolution.entry,
                *objects,
            )
        };
    }
    let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for ((index, &(.., n)), &objects) in (0u8..).zip(&ways).zip(&able) {
        if game.state.each_token(objects).count() >= u64::from(n) {
            list.push(Opt::Number(L::Count::from(index)))?;
        }
    }
    if list.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    list.push(Opt::Done)?;
    let decision = Decision::options(
        player,
        DecisionKind::Mode,
        list,
        Prompt::new(Purpose::Forage),
    );
    let answer = resolution.answer(game, &decision)?;
    let Some(Opt::Number(way)) = decision.candidates.option(answer) else {
        return Ok(Outcome::NOTHING);
    };
    let index = usize::from(!way.is_zero());
    let ((action, chosen, n), able) = (ways[index], able[index]);
    let purpose = if action == CostAction::Sacrifice {
        Purpose::Sacrifice
    } else {
        Purpose::ExileCost
    };
    let mut picked = Bitboard::EMPTY;
    while picked.one_per_stack().count() < u32::from(n) {
        let left = u32::from(n) - picked.one_per_stack().count();
        let prompt = Prompt::new(purpose).most(u16::try_from(left).unwrap_or(u16::MAX));
        let slot = resolution.described_by(chosen.filter, |resolution| {
            choices::pick(game, resolution, player, able & !picked, prompt)
        })?;
        // One Food of a stack of identical tokens.
        picked.insert(crate::zones::tokens::stack::split_one(
            game.state, game.sink, slot,
        )?);
    }
    super::pay_while_resolving(game, resolution, (action, &chosen), player, picked)?;
    crate::casting::parts::raise_foraged(game.state, game.table, player)?;
    Ok(Outcome {
        did: true,
        ..Outcome::of(picked, picked.one_per_stack().count())?
    })
}
