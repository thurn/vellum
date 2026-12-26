//! Static abilities that together say what a permanent is now, which Oracle text puts in one
//! sentence: "enchanted permanent is a colorless Food artifact with "..." and loses all other
//! card types and abilities", and "other creatures are Food artifacts in addition to their
//! other types and have "..."".

use super::Ctx;
use super::filters::Kind;
use super::words::{colors_in_pair_order, list, plural, sentence, types, with_article};
use crate::ability::Ability;
use crate::characteristics::Colors;
use crate::continuous::{LayerSpec, Modification};
use crate::effect::Objects;

/// The modifications of a static ability of the attached permanent with no condition.
fn attached(ability: &Ability) -> Option<&'static [Modification]> {
    let layer = ability.layer()?;
    (layer.affected == Objects::AttachedTo && layer.condition.is_none())
        .then_some(layer.modifications)
}

impl Ctx {
    /// The paragraph that the first of `abilities` say together when they make the attached
    /// permanent colorless, set its card type and perhaps its subtype, and replace its
    /// abilities with one, and how many abilities that is. Setting a subtype or a card type
    /// replaces the old ones
    /// ([CR 205.1a](https://yawgatog.com/resources/magic-rules/#R2051a): "the new subtype(s)
    /// replaces any existing subtypes from the appropriate set").
    pub(super) fn attached_identity(&mut self, abilities: &[Ability]) -> Option<(String, usize)> {
        let [color, kind, rest @ ..] = abilities else {
            return None;
        };
        let ([Modification::SetColorWords(colors)], [Modification::SetTypes(set)]) =
            (attached(color)?, attached(kind)?)
        else {
            return None;
        };
        if colors.read(&self.words) != Colors::NONE {
            return None;
        }
        let (subtype, lose, said) = match rest {
            [subtype, lose, ..]
                if let Some([Modification::SetSubtypeWord(word)]) = attached(subtype) =>
            {
                (Some(*word), lose, 4)
            }
            [lose, ..] => (None, lose, 3),
            [] => return None,
        };
        let [Modification::LoseAllAbilities, Modification::Grant(ix)] = attached(lose)? else {
            return None;
        };
        self.begin(&[], None);
        let who = self.modified_objects(Objects::AttachedTo);
        let mut words: Vec<String> = subtype
            .map(|word| word.read(&self.words).name().to_owned())
            .into_iter()
            .collect();
        words.extend(types(*set).iter().map(ToString::to_string));
        let types = words.join(" ");
        // The quoted ability is inside the sentence, so it ends with no period of its own.
        let granted = self.granted(*ix).replace(".\"", "\"");
        let text = sentence(&format!(
            "{who} is a colorless {types} with {granted} and loses all other card types and \
             abilities"
        ));
        Some((text, said))
    }

    /// "Enchanted creature loses all abilities and is a green and white Citizen creature with
    /// base power and toughness 1/1 named Legitimate Businessperson": one static ability that
    /// takes the abilities and sets the color, creature type and base stats. If it also sets
    /// card types, name them after the subtype (CR 205.1a).
    pub(super) fn attached_becomes(&mut self, layer: &LayerSpec) -> Option<String> {
        let [Modification::LoseAllAbilities, parts @ ..] = layer.modifications else {
            return None;
        };
        // The parts apply in their own layers, so the definition may list them in any order.
        let (mut colors, mut set, mut word, mut base, mut name) = (None, None, None, None, None);
        for &part in parts {
            let repeated = match part {
                Modification::SetColorWords(said) => colors.replace(said).is_some(),
                Modification::SetTypes(said) => set.replace(said).is_some(),
                Modification::SetSubtypeWord(said) => word.replace(said).is_some(),
                Modification::SetBasePt(power, toughness) => {
                    base.replace((power, toughness)).is_some()
                }
                Modification::SetName(said) => name.replace(said).is_some(),
                _ => return None,
            };
            if repeated {
                return None;
            }
        }
        // "Is a Coward creature": with no color set, the card types say what it becomes.
        let (Some(word), Some((power, toughness))) = (word, base) else {
            return None;
        };
        if colors.is_none() && set.is_none() {
            return None;
        }
        if layer.affected != Objects::AttachedTo || layer.condition.is_some() {
            return None;
        }
        let named = name.map_or_else(String::new, |name| format!(" named {name}"));
        let colors = colors.map_or_else(String::new, |colors| match colors.read(&self.words) {
            Colors::NONE => "colorless ".to_owned(),
            set => format!("{} ", list(&colors_in_pair_order(set), "and")),
        });
        let subtype = word.read(&self.words);
        let name = subtype.name();
        let form = match set {
            Some(set) => format!("{colors}{name} {}", types(set).join(" ")),
            None if subtype.card_type().contains(crate::Types::CREATURE) => {
                format!("{colors}{name}")
            }
            None => return None,
        };
        let who = self.modified_objects(layer.affected);
        let base = self.base_pt(*power, *toughness);
        Some(format!(
            "{who} loses all abilities and is {} with {base}{named}",
            with_article(&form)
        ))
    }

    /// "Other creatures are Food artifacts in addition to their other types and have "..."":
    /// one static ability that adds a card type and a subtype and grants an ability.
    pub(super) fn types_and_ability(&mut self, layer: &LayerSpec) -> Option<String> {
        let [
            Modification::AddTypes(set),
            Modification::AddSubtypeWord(word),
            Modification::Grant(ix),
        ] = layer.modifications
        else {
            return None;
        };
        let Objects::Other(&Objects::All { filter, .. }) = layer.affected else {
            return None;
        };
        if layer.condition.is_some() {
            return None;
        }
        let who = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
        let subtype = word.read(&self.words).name();
        let types = plural(&types(*set).join(" "));
        let granted = self.granted(*ix);
        Some(format!(
            "other {who} are {subtype} {types} in addition to their other types and have {granted}"
        ))
    }
}
