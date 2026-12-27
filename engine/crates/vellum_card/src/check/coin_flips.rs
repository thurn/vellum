//! "If you win the flip" reads the outcome of the instruction before it, so it means the coin
//! only while the flip is that instruction. A card with both results writes them as the two
//! arms of one [`Effect::If`].

use super::{Checked, Malformed};
use crate::ability::{Ability, Behavior};
use crate::effect::{Branches, Condition, Effect};

/// Whether `ability` asks about a flip only where the flip's outcome is still there to read
/// ([`Malformed::StaleFlip`]).
pub(super) const fn ability(ability: &Ability) -> Checked {
    if let Some(modal) = ability.modes() {
        let mut i = 0;
        while i < modal.modes.len() {
            if let Err(malformed) = after(modal.modes[i].effect, false) {
                return Err(malformed);
            }
            i += 1;
        }
    }
    match ability.body() {
        Behavior::Data(effect) => match after(effect, false) {
            Ok(_) => Ok(()),
            Err(malformed) => Err(malformed),
        },
        Behavior::Custom(_) => Ok(()),
    }
}

/// Whether `condition` asks how a flip came out.
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "no other condition reads a flip or holds one that does"
)]
const fn reads_flip(condition: &Condition) -> bool {
    match condition {
        Condition::WonFlip => true,
        Condition::Not(inner) => reads_flip(inner),
        Condition::All(parts) | Condition::Any(parts) => {
            let mut i = 0;
            while i < parts.len() {
                if reads_flip(&parts[i]) {
                    return true;
                }
                i += 1;
            }
            false
        }
        _ => false,
    }
}

const fn asked(condition: &Condition, stale: bool) -> Checked {
    if stale && reads_flip(condition) {
        Err(Malformed::StaleFlip)
    } else {
        Ok(())
    }
}

/// Instructions in the order written, each read after the one before.
const fn each(effects: &[Effect], mut stale: bool) -> Result<bool, Malformed> {
    let mut i = 0;
    while i < effects.len() {
        match after(&effects[i], stale) {
            Ok(next) => stale = next,
            Err(malformed) => return Err(malformed),
        }
        i += 1;
    }
    Ok(stale)
}

/// Reads `effect`, where `stale` says an instruction other than a flip left the outcome that
/// is there, and returns the same of the outcome `effect` leaves.
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "only a flip and a reflexive ability leave a flip's outcome"
)]
const fn after(effect: &Effect, stale: bool) -> Result<bool, Malformed> {
    match effect {
        Effect::FlipCoin(_) => return Ok(false),
        // A reflexive ability does nothing itself, so it leaves the outcome as it was.
        Effect::Reflexive { condition, .. } => {
            if let Some(condition) = condition
                && let Err(malformed) = asked(condition, stale)
            {
                return Err(malformed);
            }
            return Ok(stale);
        }
        _ => {}
    }
    let held = match effect.branches() {
        Branches::Sequence(effects) => return each(effects, stale),
        // Only one of them is followed, so each is read after what came before the choice.
        Branches::OneOf(effects) => {
            let mut i = 0;
            while i < effects.len() {
                if let Err(malformed) = after(&effects[i], stale) {
                    return Err(malformed);
                }
                i += 1;
            }
            Ok(true)
        }
        Branches::If {
            condition,
            then,
            otherwise,
        } => match (asked(condition, stale), after(then, stale), otherwise) {
            (Err(malformed), ..) | (_, Err(malformed), _) => Err(malformed),
            (Ok(()), Ok(_), Some(otherwise)) => after(otherwise, stale),
            (Ok(()), Ok(then), None) => Ok(then),
        },
        Branches::May(effect) | Branches::Within(effect) | Branches::Unless(effect, _) => {
            after(effect, stale)
        }
        // Read a second time, as the next player's or object's turn at it is.
        Branches::FirstWilling(accept, decline) => match after(accept, stale) {
            Ok(_) => after(decline, stale),
            Err(malformed) => Err(malformed),
        },
        Branches::ForEachPlayer(effect) | Branches::ForEachObject(effect) => {
            match after(effect, stale) {
                Ok(next) => after(effect, next),
                Err(malformed) => Err(malformed),
            }
        }
        Branches::Repeat {
            body,
            condition,
            action,
            ..
        } => match after(body, stale) {
            Ok(next) => match (condition, action) {
                (Some(condition), _) if let Err(malformed) = asked(condition, next) => {
                    Err(malformed)
                }
                (_, Some(action)) => match after(action, next) {
                    Ok(next) => after(body, next),
                    Err(malformed) => Err(malformed),
                },
                (_, None) => after(body, next),
            },
            Err(malformed) => Err(malformed),
        },
        Branches::Table(zero_or_less, rows) => {
            if let Err(malformed) = each(zero_or_less, stale) {
                return Err(malformed);
            }
            let mut i = 0;
            while i < rows.len() {
                if let Err(malformed) = each(rows[i].effect, stale) {
                    return Err(malformed);
                }
                i += 1;
            }
            Ok(true)
        }
        // Each part follows the number of flips won or lost, not one flip.
        Branches::Flips([won, lost, all]) => {
            match (after(won, true), after(lost, true), after(all, true)) {
                (Err(malformed), ..) | (_, Err(malformed), _) | (.., Err(malformed)) => {
                    Err(malformed)
                }
                (Ok(_), Ok(_), Ok(_)) => Ok(true),
            }
        }
        Branches::Single => Ok(true),
    };
    match held {
        Ok(_) => Ok(true),
        Err(malformed) => Err(malformed),
    }
}
