//! A yes or no that another player answers before an instruction is carried out or given up: a
//! counted sacrifice in place of it, or letting the controller of the effect draw instead.
//!
//! Implements: none. The resolution choice rule belongs to the choices module.

use vellum_card::{Amount, Effect, Filter, Objects, Players, Types};
use vellum_kernel::Number as _;

use crate::actions::sacrifice;
use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose, Stop};
use crate::continuous::rule_change;
use crate::interpret::scene::Outcome;
use crate::interpret::{Run, choices::yes_no};
use crate::layout::Layout;

/// [`vellum_card::ChoiceEffect::UnlessSacrifices`]. The player is asked only while they control as many
/// permanents as they would sacrifice (see CR 118.3: "A player can’t pay a cost without having
/// the necessary resources to pay it fully.").
#[cold]
#[inline(never)]
pub(super) fn sacrifices<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    count: Amount,
    filter: Filter,
    otherwise: &'static Effect,
) -> Result<Outcome<L>, Stop> {
    let needed = u64::from(run.scene().count_amount(count)?);
    if needed > 0
        && let Some(player) = run.one(players)
        && run.state().players().contains(player)
    {
        let candidates = sacrifice::candidates(run, player, filter, false);
        if run.state().each_token(candidates).count() >= needed {
            let (game, resolution) = run.resolving();
            let prompt = Prompt::new(Purpose::May);
            if yes_no(game, resolution, player, prompt, Bitboard::EMPTY)? {
                return sacrifice::chosen_instruction(
                    run,
                    players,
                    filter,
                    count,
                    Types::NONE,
                    false,
                );
            }
        }
    }
    run.carry_out(otherwise)?;
    Ok(run.registers.outcome)
}

/// [`vellum_card::ChoiceEffect::ControllersMayHaveYouDraw`]. Every controller answers before anything is done
/// (see CR 101.4), then the cards are drawn, then `otherwise` acts on the others at once.
#[cold]
#[inline(never)]
pub(super) fn controllers_may_have_you_draw<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    otherwise: &'static Effect,
) -> Result<Outcome<L>, Stop> {
    static DRAW: Effect = Effect::Draw {
        player: Players::You,
        count: Amount::ThatMany,
    };
    let asked = run.scene().objects(objects);
    let active = run.state().turn().active();
    let everyone = run.scene().players(Players::EachPlayer);
    let mut draws = 0_u16;
    let mut declined = Bitboard::EMPTY;
    for player in run.state().players_in_turn_order_from(active, everyone) {
        let state = run.state();
        let theirs = asked.filter(|slot| state.controller(slot) == player);
        // Every card that asks this names targets, and a target is a token of its own.
        for slot in state.unstacked(theirs).sorted(|slot| slot) {
            let you = run.you();
            let wanted = L::Count::try_from_i64(i64::from(draws) + 1).expect("few objects");
            let (game, resolution) = run.resolving();
            let prompt = Prompt::new(Purpose::May);
            // Nobody can choose a draw that can't happen (see CR 121.3).
            if rule_change::draws_allowed(game.state, game.table, you, wanted) == wanted
                && yes_no(game, resolution, player, prompt, Bitboard::single(slot))?
            {
                draws += 1;
            } else {
                declined.insert(slot);
            }
        }
    }
    run.registers.outcome = Outcome {
        number: L::Count::try_from_i64(i64::from(draws)).expect("no more than the objects"),
        did: draws > 0,
        ..Outcome::acted_on(run.state(), Bitboard::EMPTY)
    };
    run.carry_out(&DRAW)?;
    run.registers.outcome = Outcome::acted_on(run.state(), declined);
    run.carry_out(otherwise)?;
    Ok(run.registers.outcome)
}
