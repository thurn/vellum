//! What an Aura on a land says of the land it makes a creature: "Enchanted land is a 3/3 black
//! Ooze creature. It's still a land."

use super::words::{color_words, keywords, list};
use super::{Attached, Ctx};
use crate::Types;
use crate::continuous::{LayerSpec, Modification};
use crate::effect::{Amount, Objects};

impl Ctx {
    /// A land that what is attached to it makes a creature of a fixed size and creature type,
    /// with every card type and subtype it had, however the definition orders those changes.
    pub(super) fn attached_land_still(&mut self, layer: &LayerSpec) -> Option<String> {
        if layer.affected != Objects::AttachedTo || layer.condition.is_some() {
            return None;
        }
        let (mut base, mut color, mut with) = (None, String::new(), String::new());
        let mut creature = false;
        let mut subtypes = Vec::new();
        for &modification in layer.modifications {
            match modification {
                Modification::SetBasePt(Amount::Fixed(power), Amount::Fixed(toughness)) => {
                    base = Some(format!("{power}/{toughness}"));
                }
                Modification::AddTypes(Types::CREATURE) => creature = true,
                Modification::SetColorWords(set) => {
                    color = format!("{} ", color_words(set.read(&self.words)));
                }
                Modification::AddSubtypeWord(word) => {
                    let subtype = word.read(&self.words);
                    if !subtype.card_type().contains(Types::CREATURE) {
                        return None;
                    }
                    subtypes.push(subtype.name().to_owned());
                }
                Modification::AddKeywords(gained) => {
                    with = format!(" with {}", list(&keywords(gained), "and"));
                }
                _ => return None,
            }
        }
        let base = base?;
        // Asked of the host, not of `objects`, which would use up one of the ability's
        // references to it.
        let land = matches!(self.attached, Attached::Aura { noun: "land", .. });
        if !creature || subtypes.is_empty() || !land {
            return None;
        }
        let subtypes = subtypes.join(" ");
        Some(format!(
            "enchanted land is a {base} {color}{subtypes} creature{with}. It's still a land"
        ))
    }
}
