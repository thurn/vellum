//! The keyword lines of unearth, embalm, eternalize and recover, with Oracle's reminder text.

use super::super::card::dashed_cost;
use super::{Ability, Ctx, mana_text};
use crate::CounterKind;
use crate::ability::GraveyardCopy;
use crate::characteristics::Types;
use crate::cost::{Cost, CostPart};
use crate::render::words::number;
use crate::words::Words;

impl Ctx {
    /// Recover's whole ability ([CR 702.59a]), with Oracle's reminder text where `reminder` asks:
    /// "Recover {1}{G}", or "Recover—Pay half your life, rounded up." A creature card can't be in
    /// the graveyard as it dies, so its reminder says "another creature".
    ///
    /// [CR 702.59a]: https://yawgatog.com/resources/magic-rules/#R70259a
    pub(super) fn recover_line(&mut self, ability: &Ability, reminder: bool) -> Option<String> {
        if !ability.is_recover() {
            return None;
        }
        let cost = ability.cost();
        let (keyword, pay) = if cost.parts().is_empty() {
            let mana = mana_text(cost.mana);
            (format!("Recover {mana}"), format!("pay {mana}"))
        } else {
            let line = dashed_cost(self, cost.mana, cost.parts());
            (
                format!("Recover\u{2014}{line}."),
                self.cost_actions(*cost).join(", "),
            )
        };
        if !reminder {
            return Some(keyword);
        }
        let creature = self
            .face
            .is_some_and(|face| face.types.contains(Types::CREATURE));
        let a = if creature { "another" } else { "a" };
        Some(format!(
            "{keyword} (When {a} creature is put into your graveyard from the battlefield, you \
             may {pay}. If you do, return this card from your graveyard to your hand. Otherwise, \
             exile this card.)"
        ))
    }

    /// "Unearth {1}{R}", "Embalm {W}" or "Eternalize {5}{G}{G}", with Oracle's reminder text
    /// where `reminder` asks for it, of the abilities [`Ability::unearth`],
    /// [`Ability::embalm`] and [`Ability::eternalize`] make. Unearth's delayed exile is an
    /// ability an effect makes, which says nothing of its own.
    pub(super) fn graveyard_return_line(
        &mut self,
        ability: &Ability,
        reminder: bool,
    ) -> Option<String> {
        let mana = mana_text(ability.cost().mana);
        if ability.unearth_exile_index().is_some() {
            let cost = ability.cost();
            let (line, paid) = if cost.parts().is_empty() {
                (format!("Unearth {mana}"), mana)
            } else {
                let paid = self.keyword_cost(cost);
                let spelled = match cost.parts() {
                    // The reminder text names the counters: "Pay eight energy counters".
                    &[CostPart::PayCounters(CounterKind::Energy, n)] if cost.mana.is_zero() => {
                        format!("Pay {} energy counters", number(n))
                    }
                    _ => paid.clone(),
                };
                (format!("Unearth\u{2014}{paid}."), spelled)
            };
            return Some(if reminder {
                format!(
                    "{line} ({paid}: Return this card from your graveyard to the battlefield. It \
                     gains haste. Exile it at the beginning of the next end step or if it would \
                     leave the battlefield. Unearth only as a sorcery.)"
                )
            } else {
                line
            });
        }
        let face = self.face?;
        let (keyword, what) = match ability.graveyard_copy(face)? {
            GraveyardCopy::Embalm => ("Embalm", "a white Zombie"),
            GraveyardCopy::Eternalize => ("Eternalize", "a 4/4 black Zombie"),
        };
        // The parts printed before the card exiles itself, as in "Eternalize—{2}{W}{W},
        // Discard a card.".
        let cost = ability.cost();
        let parts = cost.parts().split_last().map_or(&[][..], |(_, rest)| rest);
        // A cost equal to the card's mana cost is said by the ability that grants it.
        let (line, paid) = if matches!(parts, [] | [CostPart::ItsManaCost]) {
            (format!("{keyword} {mana}"), mana)
        } else {
            let paid = self.cost_text(&Cost::of(cost.mana, parts));
            (format!("{keyword}\u{2014}{paid}."), paid)
        };
        if !reminder {
            return Some(line);
        }
        let subtypes = (face.subtypes.read(&Words::NONE).iter())
            .fold(String::new(), |words, subtype| words + " " + subtype.name());
        Some(format!(
            "{line} ({paid}, Exile this card from your graveyard: Create a token that's \
             a copy of it, except it's {what}{subtypes} with no mana cost. {keyword} only as a \
             sorcery.)"
        ))
    }
}
