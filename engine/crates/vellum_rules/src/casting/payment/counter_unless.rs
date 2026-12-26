//! "For each spell and ability your opponents control, counter it unless its controller pays
//! [cost]" ([`StackEffect::CounterOpponentsUnlessPaid`]).
//!
//! Implements: none. It asks for the cost of an effect, as its parent module does, and
//! counters as the counter module does.
//!
//! [`StackEffect::CounterOpponentsUnlessPaid`]: vellum_card::StackEffect::CounterOpponentsUnlessPaid

use vellum_card::{Players as CardPlayers, Prompt};

use super::{UNLESS, has_left, may_pay};
use crate::actions::counter;
use crate::bitboard::Bitboard;
use crate::card::{Flow, ManaCost};
use crate::continuous::rule_change;
use crate::ids::Seat;
use crate::interpret::Run;
use crate::layout::Layout;
use crate::state::{ObjectRef, Zone};
use vellum_kernel::stacks::TriggerBatch as _;

/// One entry of the stack that an opponent controls, and how many of the spells or abilities it
/// stands for were not paid for.
struct Unpaid<L: Layout> {
    place: usize,
    spell: Option<ObjectRef<L>>,
    controller: Seat,
    count: u64,
}

/// Each opponent in turn order decides which of their spells and abilities to pay for (see
/// [CR 118.12a]): "This means the same thing as '[A player may do something else]. If [that
/// player doesn't], [do something].'" Those not paid for are then countered, the topmost first.
///
/// [CR 118.12a]: https://yawgatog.com/resources/magic-rules/#R11812a
#[cold]
#[inline(never)]
pub(crate) fn counter_unless_paid<L: Layout>(run: &mut Run<'_, '_, L>, mana: ManaCost) -> Flow {
    let mut unpaid: Vec<Unpaid<L>> = Vec::new();
    for player in run.in_turn_order(CardPlayers::EachOpponent) {
        if has_left(run.state(), player) {
            continue;
        }
        // Topmost first. Paying a cost puts nothing on the stack, so the places stay.
        for place in (0..run.state().stack().len()).rev() {
            let entry = &run.state().stack()[place];
            if entry.controller() != player {
                continue;
            }
            let (spell, source) = (entry.spell(), entry.source());
            // Where one entry stands for several identical ones, each is paid for alone.
            let members = if L::Batch::SUPPORTED {
                entry.batch.count()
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
                unpaid.push(Unpaid {
                    place,
                    spell,
                    controller: player,
                    count: members - paid,
                });
            }
        }
    }
    // The topmost first: an entry leaving moves only the places above it.
    unpaid.sort_by_key(|entry| std::cmp::Reverse(entry.place));
    for entry in unpaid {
        for _ in 0..entry.count {
            if let Some(spell) = entry.spell {
                let Some(spell) = run.state().spell(spell) else {
                    break;
                };
                counter::counter(run.game(), spell, Zone::Graveyard)?;
            } else {
                let table = run.game().table;
                if rule_change::protects_abilities(run.state(), table, entry.controller) {
                    break;
                }
                counter::counter_ability(run.game(), entry.place)?;
            }
        }
    }
    Ok(())
}
