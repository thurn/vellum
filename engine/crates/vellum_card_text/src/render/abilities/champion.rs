//! The keyword line of champion (`crate::ability::keywords::champion`), with Oracle's reminder
//! text. The second of its abilities follows the first, whose line says it
//! ([`super::says_the_next`]).

use super::{Ability, Ctx};
use crate::filter::Filter;
use crate::render::filters::Kind;
use crate::words::Words;

/// What champion's ability does, for its plate on the stack; `None` for any other ability. The
/// card says it only in reminder text, which a plate leaves out, and the player who is asked what
/// to exile must be able to read that the permanent is sacrificed otherwise.
pub(in crate::render) fn champion_label(ability: &Ability, words: &Words) -> Option<String> {
    if ability.is_champion_return() {
        return Some(
            "When this leaves the battlefield, return the exiled card to the battlefield under \
             its owner's control."
                .to_owned(),
        );
    }
    let quality = ability.championed()?;
    let mut ctx = Ctx::bare(ability.kind());
    ctx.words = *words;
    let choice = ctx.champion_choice(quality);
    Some(format!("When this enters, {choice}."))
}

impl Ctx {
    /// The keyword line of soulbond or champion, each of which says the ability after it too.
    pub(super) fn two_ability_line(&mut self, ability: &Ability, reminder: bool) -> Option<String> {
        super::soulbond::soulbond_line(ability, reminder)
            .or_else(|| self.champion_line(ability, reminder))
    }

    /// "Champion a Goblin or Shaman (When this enters, sacrifice it unless ...)" for champion's
    /// first ability, or `None` for any other.
    fn champion_line(&mut self, ability: &Ability, reminder: bool) -> Option<String> {
        let quality = ability.championed()?;
        let object = self.beheld(quality);
        Some(if reminder {
            format!(
                "Champion {object} (When this enters, {}. When this leaves the battlefield, that \
                 card returns to the battlefield.)",
                self.champion_choice(quality)
            )
        } else {
            format!("Champion {object}")
        })
    }

    /// "Sacrifice it unless you exile another Goblin or Shaman you control".
    pub(in crate::render) fn champion_choice(&mut self, quality: Filter) -> String {
        let object = self
            .noun(quality, Kind::Permanent)
            .singular(Kind::Permanent);
        format!("sacrifice it unless you exile another {object} you control")
    }
}
