//! The keyword line of firebending ([`Ability::firebending`]), with Oracle's reminder text.

use super::{Ability, Amount, Behavior, Ctx, Effect};
use crate::effect::Players;
use crate::render::words::symbol;
use crate::words::Words;
use vellum_card::ManaGain;

/// Firebending as its plate on the stack reads it, "Firebending 2", with no reminder text; `None`
/// for any other ability.
pub(in crate::render) fn firebending_label(ability: &Ability, words: &Words) -> Option<String> {
    let mut ctx = Ctx::bare(ability.kind());
    ctx.words = *words;
    ctx.firebending_line(ability, false)
}

/// "Until end of turn, you don't lose this mana as steps and phases end."
pub(in crate::render) fn kept_until(until: crate::Duration) -> String {
    let end = if until == crate::Duration::EndOfTurn {
        "turn"
    } else {
        "combat"
    };
    format!("until end of {end}, you don't lose this mana as steps and phases end")
}

impl Ctx {
    /// "Firebending 3 (Whenever this creature attacks, add {R}{R}{R}. This mana lasts until end
    /// of combat.)", or for an amount that is no number, "Firebending X, where X is this
    /// creature's power. (Whenever this creature attacks, add X {R}. ...)"; `None` for any
    /// other ability.
    pub(super) fn firebending_line(&mut self, ability: &Ability, reminder: bool) -> Option<String> {
        if !ability.is_firebending() {
            return None;
        }
        let Behavior::Data(&Effect::Mana(ManaGain::Kept { color, amount, .. })) = ability.body()
        else {
            return None;
        };
        let (keyword, mana) = if let Amount::Fixed(n) = amount {
            (
                format!("Firebending {n}"),
                symbol(color).repeat(usize::from(n)),
            )
        } else {
            (
                format!("Firebending X, where X is {}.", self.amount(amount)),
                format!("X {}", symbol(color)),
            )
        };
        if !reminder {
            return Some(keyword);
        }
        Some(format!(
            "{keyword} (Whenever this creature attacks, add {mana}. This mana lasts until end of \
             combat.)"
        ))
    }

    /// "Add {R}{R}{R}{G}{G}{G}. Until end of turn, you don't lose this mana as steps and phases
    /// end": kept mana of several kinds is added and kept in the same words (Savage Ventmaw).
    pub(in crate::render) fn add_kept_kinds(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let (_, but_last) = effects.split_last()?;
        if but_last.is_empty() {
            return None;
        }
        let mut mana = String::new();
        let mut kept = None;
        for effect in effects {
            let &Effect::Mana(ManaGain::Kept {
                player: Players::You,
                color,
                amount: Amount::Fixed(n),
                until,
            }) = effect
            else {
                return None;
            };
            if kept.is_some_and(|kept| kept != until) {
                return None;
            }
            kept = Some(until);
            mana.push_str(&symbol(color).repeat(usize::from(n)));
        }
        let add = self.clause(Players::You, ("add", "adds"), |_| mana);
        Some(vec![add, kept_until(kept?)])
    }
}
