//! "Any other player may pay 2 life. If a player does, ..." ([`Effect::FirstToPay`]).
//!
//! Implements: none. The rules on payments and on resolution choices belong to other modules.

use vellum_card::{Cost, CostPart, Effect, Players, Zone};

use super::Run;
use crate::card::Stop;
use crate::casting::payment::{self, UNLESS_LIFE};
use crate::interpret::Outcome;
use crate::layout::Layout;

/// Each of `players` in turn order (see CR 101.4) is asked to pay `cost`, about the cards `paid`
/// moves or the spell it counters, until one does. The cost is life, or the mana cost of the spell
/// ([`CostPart::ItsManaCost`]). One who can't pay is not asked (see CR 118.3). The first
/// who pays is [`Players::ThatPlayer`] while `paid` is carried out, and if none does, `unpaid` is.
/// With no card to move there is nothing to pay for, and nobody is asked.
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    cost: Cost,
    paid: &'static Effect,
    unpaid: &'static Effect,
) -> Result<Outcome<L>, Stop> {
    let before = run.registers.outcome;
    let outer = run.registers.that_player;
    let about = if let Effect::PutIntoGraveyard(objects) = *paid {
        run.elsewhere_than(objects, Zone::Graveyard)
    } else if let Effect::Counter(objects) = *paid {
        run.scene().objects(objects)
    } else {
        unreachable!("the load check refuses any other payment's effect")
    };
    if !about.is_empty() {
        for player in run.in_turn_order(players) {
            let did_pay = match *cost.parts() {
                [CostPart::Life(life)] => {
                    let (game, resolution) = run.resolving();
                    let life = L::Life::from(life);
                    payment::may_pay_life(game, resolution, player, life, UNLESS_LIFE, about)?
                }
                [CostPart::ItsManaCost] => payment::may_pay_spell_cost(run, player, about)?,
                _ => unreachable!("the load check refuses any other cost"),
            };
            if did_pay {
                run.registers.that_player = Some(player);
                run.registers.outcome = before;
                run.carry_out(paid)?;
                run.registers.that_player = outer;
                return Ok(run.registers.outcome);
            }
        }
    }
    run.registers.outcome = before;
    run.carry_out(unpaid)?;
    Ok(run.registers.outcome)
}
