//! The keyword lines of unearth, embalm and eternalize, with Oracle's reminder text.

use super::{Ability, Ctx, mana_text};
use crate::ability::GraveyardCopy;
use crate::cost::{Cost, CostPart};
use crate::words::Words;

impl Ctx {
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
            return Some(if reminder {
                format!(
                    "Unearth {mana} ({mana}: Return this card from your graveyard to the \
                     battlefield. It gains haste. Exile it at the beginning of the next end step \
                     or if it would leave the battlefield. Unearth only as a sorcery.)"
                )
            } else {
                format!("Unearth {mana}")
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
