//! "For each spell and ability your opponents control, counter it unless its controller pays
//! [cost]" ([`StackEffect::CounterOpponentsUnlessPaid`]).
//!
//! Implements: none. Asks for an effect's cost and counters, under its callers' rules.
//!
//! [`StackEffect::CounterOpponentsUnlessPaid`]: vellum_card::StackEffect::CounterOpponentsUnlessPaid

use vellum_card::{Players as CardPlayers, Prompt};

use super::{UNLESS, has_left, may_pay};
use crate::actions::counter;
use crate::bitboard::Bitboard;
use crate::card::{Flow, ManaCost};
use crate::interpret::Run;
use crate::layout::Layout;
use crate::state::{State, Zone};
use vellum_kernel::stacks::{Places, TriggerBatch as _};

/// Each opponent in turn order decides which of their spells and abilities to pay for (see
/// [CR 118.12a]): "This means the same thing as '[A player may do something else]. If [that
/// player doesn't], [do something].'" Those not paid for are then countered, the topmost first.
///
/// [CR 118.12a]: https://yawgatog.com/resources/magic-rules/#R11812a
#[cold]
#[inline(never)]
pub(crate) fn counter_unless_paid<L: Layout>(run: &mut Run<'_, '_, L>, mana: ManaCost) -> Flow {
    let mut unpaid: Vec<counter::Named<L>> = Vec::new();
    // Paying a cost puts nothing on the stack, but a token tapped for mana that leaves its stack of
    // tokens takes its own copies out of an entry, so each entry is found again after a payment.
    let before = run.state().stack_places();
    let entries = run.state().stack().len();
    for player in run.in_turn_order(CardPlayers::EachOpponent) {
        if has_left(run.state(), player) {
            continue;
        }
        // Topmost first.
        for place in (0..entries).rev() {
            let now = run.state().stack_place_since(&before, place);
            let entry = &run.state().stack()[now];
            if entry.controller() != player {
                continue;
            }
            let (spell, source) = (entry.spell(), entry.source());
            // Where one entry stands for several identical ones, each is paid for alone.
            let members = if L::Batch::SUPPORTED {
                before.copies(place)
            } else {
                1
            };
            let about = spell
                .or_else(|| {
                    source
                        .and_then(|source| run.state().current(source))
                        .map(vellum_kernel::reference::Current::reference)
                })
                // An ability's source is named only where everyone can see it.
                .filter(|object| {
                    let zone = run.state().object(object.slot).zone();
                    spell.is_some()
                        || matches!(zone, Zone::Battlefield | Zone::Graveyard | Zone::Exile)
                })
                .map_or(Bitboard::EMPTY, |object| Bitboard::single(object.slot));
            let mut paid = 0;
            while paid < members {
                let (game, resolution) = run.resolving();
                let prompt: Prompt = UNLESS;
                if !may_pay(game, resolution, player, mana, prompt, about)? {
                    break;
                }
                paid += 1;
            }
            // Having declined one of identical abilities, the player is not asked for the rest.
            if paid < members {
                unpaid.push(counter::Named {
                    place,
                    spell,
                    controller: player,
                    count: members - paid,
                });
            }
        }
    }
    if L::Batch::SUPPORTED && run.state().stack().len() > entries {
        unpaid = in_parts(run.state(), &before, unpaid);
    }
    // The topmost first: an entry leaving moves only the places above it.
    unpaid.sort_by_key(|entry| std::cmp::Reverse(entry.place));
    counter::each_named(run, unpaid)?;
    Ok(())
}

/// The copies of `unpaid`, whose places are those of `before`, where they are now: in each of the
/// entries that theirs has been set apart into.
#[cold]
#[inline(never)]
fn in_parts<L: Layout>(
    s: &State<L>,
    before: &Places,
    unpaid: Vec<counter::Named<L>>,
) -> Vec<counter::Named<L>> {
    let mut parts = Vec::with_capacity(unpaid.len());
    for named in unpaid {
        let mut left = named.count;
        let mut place = s.stack_place_since(before, named.place);
        while left > 0 {
            let count = left.min(s.stack()[place].batch.count());
            parts.push(counter::Named {
                place,
                spell: named.spell,
                controller: named.controller,
                count,
            });
            left -= count;
            place += 1;
        }
    }
    parts
}
