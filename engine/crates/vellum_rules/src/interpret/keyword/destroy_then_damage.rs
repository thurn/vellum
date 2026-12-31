//! Destroying a set of permanents, then dealing a player damage equal to their total power.
//!
//! Implements: none. The destroy and damage modules declare the rules of the two events.

use vellum_card::{Objects, Players, Regeneration, Types};
use vellum_kernel::Number as _;

use crate::PlayerSet;
use crate::actions::destroy;
use crate::combat::damage::excess::Excess;
use crate::combat::damage::{OneGain, note_player};
use crate::continuous::layers;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::event::Recipient;

/// [`KeywordEffect::DestroyThenDamageByPower`](vellum_card::KeywordEffect::DestroyThenDamageByPower):
/// destroys the permanents `objects` names at once, then has the source deal `players` damage
/// equal to the total power of all of them. A permanent that left counts with the power it had
/// just before the destruction, and one that stayed with its power afterwards, without what a
/// creature destroyed beside it gave it (see [CR 608.2h]): "the effect uses the current
/// information of that object if it's in the public zone it was expected to be in". One that
/// stayed and is no longer a creature adds nothing (see [CR 208.3]): "A noncreature permanent has
/// no power or toughness". A power below zero lowers the total, and a total of zero or less deals
/// no damage. No state-based action comes between the two, so what triggers on the deaths resolves
/// after the damage. The outcome is that of the destruction.
///
/// [CR 208.3]: https://yawgatog.com/resources/magic-rules/#R2083
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    players: Players,
) -> Result<Outcome<L>, Full> {
    let game = run.game();
    layers::refresh(game.state, game.table, game.sink)?;
    let s = run.state();
    let set = run.permanents(objects).slots();
    // A stack of tokens is one slot, and each of its tokens has the power.
    let before = s
        .each_token(set)
        .fold(Vec::new(), |mut before, slot, tokens| {
            let count = i64::try_from(tokens).unwrap_or(i64::MAX);
            before.push((s.object_ref(slot), s.derived(slot).power.to_i64(), count));
            before
        });
    let players = run.scene().players(players);
    // The destruction is one event, and the damage after it another.
    let records = run.game().sink.records();
    if records {
        run.game().sink.together();
    }
    let destroyed = destroy::instruction(run, objects, Regeneration::Allowed);
    if records {
        run.game().sink.apart();
    }
    let destroyed = destroyed?;
    let game = run.game();
    game.state.end_event();
    layers::refresh(game.state, game.table, game.sink)?;
    let s = run.state();
    let total = before.iter().fold(0_i64, |total, &(object, last, count)| {
        let power = match s.permanent(object) {
            Some(stayed) => {
                let now = s.derived(stayed.slot());
                if now.types.contains(Types::CREATURE) {
                    now.power.to_i64()
                } else {
                    0
                }
            }
            None => last,
        };
        total.saturating_add(power.saturating_mul(count))
    });
    if total <= 0 {
        return Ok(destroyed);
    }
    let amount = L::Count::try_from_i64(total).ok_or_else(Full::here)?;
    let Some(source) = run.resolution().needed_source() else {
        return Ok(destroyed);
    };
    let lost = run.sum_life_lost();
    let mut gain = OneGain::new(run.game());
    gain.share_among(run.game(), &[(source, amount, 1)], (Some(players), None))?;
    let mut to_players = PlayerSet::NOBODY;
    for player in run.state().players_in_turn_order(players) {
        let (damage, to) = gain.deal(run.game(), source, Recipient::Player(player), amount)?;
        note_player::<L>(&mut to_players, damage, to);
    }
    let mut excess = Excess::new(run.game().table);
    gain.gain(run.game(), &mut excess)?;
    excess.keep(run);
    run.dealt_to_players(to_players);
    run.match_life_lost(lost)?;
    Ok(destroyed)
}
