//! Creates one token for each matching permanent, then pairs each token with a different one to
//! fight ([`vellum_card::KeywordEffect::FightPairedTokens`]).
//!
//! Implements: none. Uses token creation and non-targeting fight rules (see CR 701.7a, CR 701.14a, CR 701.14b).

use vellum_card::{Amount, Arrival, CardDef, Objects, Players};
use vellum_kernel::stacks::TokenMultiplicity as _;

use crate::card::Stop;
use crate::interpret::{Outcome, Run, fight};
use crate::layout::Layout;
use crate::state::ObjectRef;
use crate::zones::tokens::{self, stack::split_one};

/// Creates one `token` for each permanent matching `against`, then has each created token fight a
/// different one of those permanents (see CR 701.14a).
///
/// Stacked token permanents on either side are split into single tokens so that each creature
/// fights separately rather than sharing one stack slot. If replacement effects create extra or
/// different tokens, tokens matching `token` are paired first, then any other tokens created by
/// the same instruction (for example, when a replacement changes the token's characteristics).
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    token: &'static CardDef,
    against: Objects,
) -> Result<Outcome<L>, Stop> {
    let game = run.game();
    crate::continuous::layers::refresh(game.state, game.table, game.sink)?;

    // Expand stacked opponent tokens so each individual creature is paired with its own token.
    let mut foes: Vec<ObjectRef<L>> = Vec::new();
    for slot in run
        .permanents(against)
        .slots()
        .one_per_stack()
        .sorted(|slot| slot)
    {
        let mut remaining = {
            let state = run.state();
            if state.permanent_at(slot).is_none() {
                continue;
            }
            if L::Multiplicity::SUPPORTED {
                state.multiplicity(slot)
            } else {
                1
            }
        };
        while remaining > 1 {
            let game = run.game();
            let one = split_one(game.state, game.sink, slot)?;
            if one == slot {
                break;
            }
            foes.push(game.state.object_ref(one));
            remaining -= 1;
        }
        let state = run.state();
        if state.permanent_at(slot).is_some() {
            foes.push(state.object_ref(slot));
        }
    }
    if foes.is_empty() {
        return Ok(Outcome::NOTHING);
    }

    let count = u8::try_from(foes.len()).unwrap_or(u8::MAX);
    let outcome = tokens::create_instruction(
        run,
        Players::You,
        token,
        Amount::Fixed(count),
        Arrival::NONE,
    )?;
    let created = outcome.objects;
    if created.is_empty() {
        return Ok(outcome);
    }

    // Prefer tokens whose definition matches `token` (e.g., ignore extra tokens added by
    // replacements like Chatterfang), then fall back to any remaining created tokens (e.g., when
    // a replacement like Divine Visitation replaces the token kind).
    let mut fighters: Vec<ObjectRef<L>> = Vec::with_capacity(foes.len());
    let mut all_created = created;
    let sorted_created = created.one_per_stack().sorted(|slot| slot);
    for pass_match in [true, false] {
        for &slot in &sorted_created {
            if fighters.len() >= foes.len() {
                break;
            }
            let matches = {
                let game = run.game();
                if game.state.permanent_at(slot).is_none() {
                    continue;
                }
                game.state
                    .card_def(game.table, slot)
                    .is_some_and(|def| std::ptr::eq(def, token))
            };
            if matches != pass_match {
                continue;
            }
            let mut remaining = if L::Multiplicity::SUPPORTED {
                run.state().multiplicity(slot)
            } else {
                1
            };
            while remaining > 1 && fighters.len() < foes.len() {
                let game = run.game();
                let one = split_one(game.state, game.sink, slot)?;
                if one == slot {
                    break;
                }
                all_created.insert(one);
                fighters.push(game.state.object_ref(one));
                remaining -= 1;
            }
            if fighters.len() < foes.len() {
                let state = run.state();
                if state.permanent_at(slot).is_some() {
                    fighters.push(state.object_ref(slot));
                }
            }
        }
    }

    // Each fight re-checks that both objects are still creatures on the battlefield (see CR 701.14b).
    for (fighter, foe) in fighters.into_iter().zip(foes) {
        fight::fight_pair(run, fighter, foe)?;
    }
    Ok(Outcome::acted_on(run.state(), all_created))
}
