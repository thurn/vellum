//! Static abilities that together say what a permanent is now, which Oracle text puts in one
//! sentence: "enchanted permanent is a colorless Food artifact with "..." and loses all other
//! card types and abilities", and "other creatures are Food artifacts in addition to their
//! other types and have "..."".

use super::Ctx;
use super::filters::Kind;
use super::words::{plural, sentence, types};
use crate::ability::Ability;
use crate::characteristics::Colors;
use crate::continuous::{LayerSpec, Modification};
use crate::effect::Objects;

/// How many abilities [`Ctx::attached_identity`] says.
pub(super) const ATTACHED_IDENTITY: usize = 4;

/// The modifications of a static ability of the attached permanent with no condition.
fn attached(ability: &Ability) -> Option<&'static [Modification]> {
    let layer = ability.layer()?;
    (layer.affected == Objects::AttachedTo && layer.condition.is_none())
        .then_some(layer.modifications)
}

impl Ctx {
    /// The paragraph that the first [`ATTACHED_IDENTITY`] of `abilities` say together when
    /// they make the attached permanent colorless, set its card type and subtype, and replace
    /// its abilities with one. Setting a subtype or a card type replaces the old ones
    /// ([CR 205.1a](https://yawgatog.com/resources/magic-rules/#R2051a): "the new subtype(s)
    /// replaces any existing subtypes from the appropriate set").
    pub(super) fn attached_identity(&mut self, abilities: &[Ability]) -> Option<String> {
        let [color, kind, subtype, lose, ..] = abilities else {
            return None;
        };
        let (
            [Modification::SetColorWords(colors)],
            [Modification::SetTypes(set)],
            [Modification::SetSubtypeWord(word)],
            [Modification::LoseAllAbilities, Modification::Grant(ix)],
        ) = (
            attached(color)?,
            attached(kind)?,
            attached(subtype)?,
            attached(lose)?,
        )
        else {
            return None;
        };
        if colors.read(&self.words) != Colors::NONE {
            return None;
        }
        self.begin(&[], None);
        let who = self.modified_objects(Objects::AttachedTo);
        let subtype = word.read(&self.words).name();
        let types = types(*set).join(" ");
        // The quoted ability is inside the sentence, so it ends with no period of its own.
        let granted = self.granted(*ix).replace(".\"", "\"");
        Some(sentence(&format!(
            "{who} is a colorless {subtype} {types} with {granted} and loses all other card \
             types and abilities"
        )))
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
