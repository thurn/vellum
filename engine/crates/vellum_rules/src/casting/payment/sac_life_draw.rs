//! Paying a compound [`Effect::Unless`] cost consisting of sacrificing permanents, paying life,
//! and having a targeted opponent draw cards (see CR 118.3, see CR 119.4, see CR 121.1).
//!
//! Implements: none. Pays an unless cost as the enclosing module does.

use vellum_card::{Filter, Players, SpecIx, TargetKind};

use super::together::unless_sacrifices;
use crate::card::Stop;
use crate::continuous::rule_change;
use crate::filter::Evaluate as _;
use crate::game::life;
use crate::ids::Seat;
use crate::interpret::Run;
use crate::layout::Layout;
use crate::zones::drawing;

/// Offers `player` the option to sacrifice `sac` permanents matching `filter`, pay `life` life,
/// and have the targeted opponent draw `draw` cards. If the player cannot pay every part or
/// declines, nothing is sacrificed, no life is paid, and no cards are drawn.
#[cold]
#[inline(never)]
pub(super) fn unless_sac_life_draw<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    filter: Filter,
    sac: u8,
    life_cost: u8,
    draw_count: u8,
) -> Result<bool, Stop> {
    let target_spec = {
        let (_, resolution) = run.resolving();
        resolution
            .ability
            .targets()
            .iter()
            .position(|spec| spec.kind == TargetKind::Player)
            .and_then(|i| u8::try_from(i).ok().map(SpecIx::new))
    };
    let Some(spec) = target_spec else {
        return Ok(false);
    };
    let Some(opponent) = run.one(Players::Target(spec)) else {
        return Ok(false);
    };
    let (game, resolution) = run.resolving();
    if !life::can_pay_to_cast(game.state, game.table, player, life_cost) {
        return Ok(false);
    }
    let you = resolution.controller();
    if rule_change::cant_cause_sacrifice(game.state, game.table, player, you) {
        return Ok(false);
    }
    let words = resolution.words(game);
    let battlefield = game.state.in_zone(crate::state::Zone::Battlefield);
    let yours = battlefield.filter(|slot| game.state.controller(slot) == player);
    let sacrificable = rule_change::sacrificable(game.state, game.table, yours);
    let sacrificable = rule_change::without_protected_tokens(
        game.state,
        game.table,
        &resolution.entry,
        sacrificable,
    );
    let available = filter.select(game.state, game.table, sacrificable, player, &words);
    if game.state.each_token(available).count() < u64::from(sac) {
        return Ok(false);
    }
    // `unless_sacrifices` prompts once (yes/no and picking `sac` permanents).
    if !unless_sacrifices(run, player, filter, sac)? {
        return Ok(false);
    }
    let (game, _) = run.resolving();
    life::pay(game, player, L::Life::from(life_cost))?;
    drawing::draw(game, opponent, L::Count::from(draw_count))?;
    Ok(true)
}
