//! Distributing counters among untargeted permanents as a spell or ability resolves.
//!
//! Implements: none. The question is one of CR 608.2d and the counters are those of CR 122.6.

use vellum_card::{Effect, Filter, Objects, Prompt, Purpose, Zone};

use super::Putter;
use super::together::{Together, listened};
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::choices;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::event::CounterAction;
use crate::state::CounterKind;

/// [`Effect::DistributeCountersBy`](vellum_card::Effect::DistributeCountersBy): [`instruction`]
/// with the number read as this applies. A share is asked as a byte, so no more than 255 counters
/// are divided.
pub(crate) fn counted<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &Effect,
) -> Result<Outcome<L>, Stop> {
    let Effect::DistributeCountersBy {
        objects,
        kind,
        count,
        some,
    } = *effect
    else {
        return Ok(Outcome::NOTHING);
    };
    let count = run.scene().count_amount(count)?;
    let count = u8::try_from(count).unwrap_or(u8::MAX);
    instruction(run, objects, kind, count, some)
}

/// [`Effect::DistributeCounters`](vellum_card::Effect::DistributeCounters): "Distribute [count]
/// [kind] counters among any number of [objects]" (see [CR 608.2d]): "the player chooses the
/// amount and division such that each chosen player or object receives at least one of whatever
/// is being divided." The controller of what resolves gives each of the objects a share in
/// turn, and none is the share of one they do not choose. The last object gets what is left, and
/// nothing is asked once none is. The outcome is the counters put.
///
/// None of the objects need be chosen (see [CR 107.1c]): "If a rule or ability instructs a player
/// to choose 'any number,' that player may choose any positive number or zero." The controller is
/// asked first whether to distribute at all, unless `some` of them must be chosen, or the
/// instruction is "among it and any number of [others]" and its "it" is still there.
///
/// [CR 107.1c]: https://yawgatog.com/resources/magic-rules/#R1071c
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    kind: CounterKind,
    count: u8,
    some: bool,
) -> Result<Outcome<L>, Stop> {
    let named = run.scene().objects(objects);
    let among_it = matches!(
        objects,
        Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::AnyOf(&[Filter::OneOf(&Objects::This), _]),
        }
    ) && !(named & run.scene().objects(Objects::This)).is_empty();
    let may_choose_none = !some && !among_it;
    let (game, resolution) = run.resolving();
    let player = resolution.controller();
    // Tokens of one stack are recipients apart, and no more of them than there are counters
    // can get one.
    let mut recipients = Bitboard::EMPTY;
    for slot in named.one_per_stack().sorted(|slot| slot) {
        if game.state.permanent_at(slot).is_none() {
            continue;
        }
        let apart = game.state.multiplicity(slot).min(u64::from(count));
        for _ in 0..apart {
            recipients.insert(crate::zones::tokens::stack::split_one(
                game.state, game.sink, slot,
            )?);
        }
    }
    if may_choose_none
        && count > 0
        && !recipients.is_empty()
        && !choices::yes_no(
            game,
            resolution,
            player,
            Prompt::new(Purpose::May),
            recipients,
        )?
    {
        return Ok(Outcome::NOTHING);
    }
    let mut left = count;
    let mut affected = Bitboard::EMPTY;
    let mut waiting = recipients;
    let mut shares = Vec::new();
    while left > 0
        && let Some(slot) = waiting.min(|slot| slot)
    {
        let share = if game.state.each_token(waiting).count() == 1 {
            left
        } else {
            let prompt = Prompt::new(Purpose::DistributeCounters)
                .count(u16::from(left))
                .most(u16::from(left));
            choices::share(game, resolution, player, left, waiting, prompt)?
        };
        waiting.remove(slot);
        if share > 0 {
            affected.insert(slot);
            shares.push((slot, L::Count::from(share)));
            left -= share;
        }
    }
    let by = Putter::effect(player);
    let mut together = listened(game.table).then(|| Together::new(by));
    for (slot, share) in shares {
        let Some(permanent) = game.state.permanent_at(slot) else {
            continue;
        };
        match &mut together {
            Some(together) => together.add(game, permanent, kind, share, CounterAction::Plain)?,
            None => super::add(game, permanent, kind, share, by)?,
        }
    }
    if let Some(together) = together {
        together.finish(game.state, game.table)?;
    }
    Ok(Outcome::of(affected, u32::from(count - left))?)
}
