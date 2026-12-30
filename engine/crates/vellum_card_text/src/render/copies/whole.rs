//! The exceptions of a copy said as one description of the token.

use super::{Ctx, with_article};
use crate::effect::{Amount, CopyChange};
use crate::render::words;

impl Ctx {
    /// The exceptions said as one description of the token, where they make one: "it's a 5/5
    /// black Demon", with power, toughness, colors and creature type in one.
    pub(super) fn whole_exception(
        &mut self,
        changes: &[CopyChange],
        count: Amount,
    ) -> Option<String> {
        match changes {
            [
                CopyChange::WithoutSupertypes(set),
                CopyChange::StartingLoyalty(n),
            ] if *set == crate::Supertypes::LEGENDARY && count == Amount::Fixed(1) => {
                Some(format!("not legendary and its starting loyalty is {n}"))
            }
            // "Except it's a 0/2 Thopter artifact creature with flying in addition to its
            // other types".
            [
                CopyChange::PowerToughness(p, t),
                CopyChange::AddSubtype(subtype),
                CopyChange::AddCardTypes(types),
                CopyChange::AddKeywords(keywords),
            ] if count == Amount::Fixed(1) => {
                let types = words::a_types(*types);
                let types = types.split_once(' ').map_or("", |(_, types)| types);
                let what = with_article(&format!("{p}/{t} {} {types}", subtype.name()));
                let keywords = words::list(&words::keywords(*keywords), "and");
                Some(format!(
                    "{what} with {keywords} in addition to its other types"
                ))
            }
            // "Except they're 3/3 Dragon creatures in addition to their other types, and they have
            // flying", of several tokens.
            [
                CopyChange::PowerToughness(p, t),
                CopyChange::AddSubtype(subtype),
                CopyChange::AddCardTypes(types),
                CopyChange::AddKeywords(keywords),
            ] => {
                let types = words::plural_types(*types);
                let keywords = words::list(&words::keywords(*keywords), "and");
                Some(format!(
                    "{p}/{t} {} {types} in addition to their other types, and they have {keywords}",
                    subtype.name()
                ))
            }
            // "Except it's a 3/3 Golem artifact creature in addition to its other types".
            [
                CopyChange::PowerToughness(p, t),
                CopyChange::AddSubtype(subtype),
                CopyChange::AddCardTypes(types),
            ] if count == Amount::Fixed(1) => {
                let types = words::a_types(*types);
                let types = types.split_once(' ').map_or("", |(_, types)| types);
                let what = with_article(&format!("{p}/{t} {} {types}", subtype.name()));
                Some(format!("{what} in addition to its other types"))
            }
            [
                CopyChange::PowerToughness(p, t),
                CopyChange::Colors(colors),
                CopyChange::CreatureType(subtype),
            ] if count == Amount::Fixed(1) => {
                let colors = words::color_words(colors.read(&self.words));
                Some(with_article(&format!(
                    "{p}/{t} {colors} {}",
                    subtype.name()
                )))
            }
            // "Except it's a Food artifact with "...," and it loses all other card types", with a
            // comma in place of the quoted sentence's period.
            [
                CopyChange::SetCardTypes(types),
                CopyChange::CreatureType(subtype),
                CopyChange::Has(ix),
            ] if count == Amount::Fixed(1) => {
                let types = words::types(*types).join(" ");
                let kind = with_article(&format!("{} {types}", subtype.name()));
                let this = std::mem::replace(&mut self.this, "this token".to_owned());
                let granted = self.granted(*ix).replace(".\"", ",\"");
                self.this = this;
                Some(format!(
                    "{kind} with {granted} and it loses all other card types"
                ))
            }
            // "Except it's a 1/1 red Balloon creature in addition to its other colors and
            // types", then what it has.
            [
                CopyChange::PowerToughness(p, t),
                CopyChange::AddColors(colors),
                CopyChange::AddSubtype(subtype),
                rest @ ..,
            ] if count == Amount::Fixed(1) => {
                let colors = words::color_words(colors.read(&self.words));
                let what = with_article(&format!("{p}/{t} {colors} {}", subtype.name()));
                let mut has = String::new();
                for &change in rest {
                    has.push_str(" and ");
                    has.push_str(&self.copy_change(change, false));
                }
                Some(format!(
                    "{what} creature in addition to its other colors and types{has}"
                ))
            }
            _ if count == Amount::Fixed(1) => self
                .kept_types_exception(changes)
                .or_else(|| self.creature_instead(changes)),
            _ => None,
        }
    }

    /// A new power and toughness with creature and card types "in addition to its other types".
    fn kept_types_exception(&mut self, changes: &[CopyChange]) -> Option<String> {
        match changes {
            // "Except it's a 3/3 black Zombie creature in addition to its other types".
            [
                CopyChange::PowerToughness(p, t),
                CopyChange::Colors(colors),
                CopyChange::AddSubtype(subtype),
                CopyChange::AddCardTypes(types),
            ] => {
                let colors = words::color_words(colors.read(&self.words));
                let types = words::types(*types).join(" ");
                let what = with_article(&format!("{p}/{t} {colors} {} {types}", subtype.name()));
                Some(format!("{what} in addition to its other types"))
            }
            // "Except it's a 1/1 Food Golem artifact creature in addition to its other types and
            // it has "...."".
            [
                CopyChange::PowerToughness(p, t),
                CopyChange::AddSubtype(first),
                CopyChange::AddSubtype(second),
                CopyChange::AddCardTypes(types),
                CopyChange::Has(ix),
            ] => {
                let types = words::types(*types).join(" ");
                let kind = format!("{} {} {types}", first.name(), second.name());
                let what = with_article(&format!("{p}/{t} {kind}"));
                let this = std::mem::replace(&mut self.this, "this token".to_owned());
                let granted = self.granted(*ix);
                self.this = this;
                Some(format!(
                    "{what} in addition to its other types and it has {granted}"
                ))
            }
            _ => None,
        }
    }
}
