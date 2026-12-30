//! The words of one change a copy makes to what it copies (CR 707.9).

use super::{CopyChange, Ctx, given_supertypes, groups, with_article};

impl Ctx {
    /// One change a copy exception makes, as "except" says it: "it's 7/7", "it's an Illusion
    /// in addition to its other types", "it has \"...\"" (CR 707.9).
    pub(in crate::render) fn copy_change(&mut self, change: CopyChange, plural: bool) -> String {
        let is = if plural { "they're" } else { "it's" };
        let has = if plural { "they have" } else { "it has" };
        let possessive = if plural { "their" } else { "its" };
        match change {
            CopyChange::PowerToughness(p, t) => format!("{is} {p}/{t}"),
            CopyChange::WithoutSoulbond => if plural {
                "they lose soulbond"
            } else {
                "it loses soulbond"
            }
            .to_owned(),
            CopyChange::SourcePowerToughness => format!(
                "{possessive} power and toughness are equal to {}'s power and toughness",
                self.this
            ),
            CopyChange::GroupPowerToughness => groups::totals(possessive, " and"),
            CopyChange::HalfLastPowerToughnessUp => format!(
                "{possessive} power is half that creature's power and {possessive} toughness is \
                 half that creature's toughness. Round up each time"
            ),
            CopyChange::AddSubtype(subtype) => format!(
                "{is} {} in addition to {possessive} other types",
                with_article(subtype.name())
            ),
            CopyChange::AddCardTypes(types) => {
                let types = if plural {
                    crate::render::words::plural_types(types)
                } else {
                    crate::render::words::a_types(types)
                };
                format!("{is} {types} in addition to {possessive} other types")
            }
            CopyChange::SetCardTypes(types) => {
                let types = if plural {
                    crate::render::words::plural_types(types)
                } else {
                    crate::render::words::a_types(types)
                };
                let lose = if plural { "they lose" } else { "it loses" };
                format!("{is} {types} and {lose} all other card types")
            }
            CopyChange::CreatureType(subtype) | CopyChange::OnlySubtype(subtype) => {
                format!("{is} {}", with_article(subtype.name()))
            }
            CopyChange::Name(name) => format!("{possessive} name is {name}"),
            CopyChange::WithoutSupertypes(_) => if plural {
                "they aren't legendary"
            } else {
                "it isn't legendary"
            }
            .to_owned(),
            CopyChange::WithSupertypes(set) => given_supertypes(set, is, possessive),
            CopyChange::IfCreature {
                except,
                counter,
                count,
            } => self.creature_exception(except, counter, count),
            CopyChange::IfNotCreature(then) => self.noncreature_exception("it", then),
            CopyChange::Colors(colors) => {
                let words = crate::render::words::colors(colors.read(&self.words));
                format!("{is} {}", crate::render::words::list(&words, "and"))
            }
            CopyChange::AddColors(colors) => {
                let words = crate::render::words::colors(colors.read(&self.words));
                format!(
                    "{is} {} in addition to {possessive} other colors",
                    crate::render::words::list(&words, "and")
                )
            }
            CopyChange::KeepColors => {
                let dont = if plural { "they don't" } else { "it doesn't" };
                format!("{dont} copy that creature's color")
            }
            CopyChange::AddKeywords(keywords) => format!(
                "{has} {}",
                crate::render::words::list(&crate::render::words::keywords(keywords), "and")
            ),
            CopyChange::WithoutManaCost => format!("{has} no mana cost"),
            CopyChange::StartingLoyalty(n) => format!("{possessive} starting loyalty is {n}"),
            CopyChange::StartingLoyaltyOfSacrificed => format!("{has} starting loyalty X"),
            CopyChange::Has(ix) if self.is_this_ability(ix) => format!("{has} this ability"),
            CopyChange::Has(ix) => format!("{has} {}", self.granted(ix)),
        }
    }
}
