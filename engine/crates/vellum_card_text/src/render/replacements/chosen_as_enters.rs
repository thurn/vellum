//! "As this enchantment enters, choose a color": what a permanent's controller, or an opponent,
//! chooses as it enters.

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::number;
use super::happening::{card_type_among, creature_type_among};
use crate::continuous::{ChosenKind, Rewrite};
use crate::filter::Filter;

impl Ctx {
    /// The clause of a choice made as `this` enters. Nothing for a rewrite that is no such choice.
    #[allow(clippy::too_many_lines, reason = "one arm per kind of choice")]
    pub(super) fn chosen_as_enters(&mut self, this: &str, rewrite: Rewrite) -> Vec<String> {
        match rewrite {
            Rewrite::ChooseKeywords { among, count } => {
                let words: Vec<String> = (among.iter())
                    .flat_map(|&keyword| super::super::words::keywords(keyword))
                    .collect();
                vec![format!(
                    "as {this} enters, choose {} abilities from among {}",
                    number(count),
                    super::super::words::list(&words, "and")
                )]
            }
            Rewrite::ChooseSharedCardType(n) => {
                vec![super::super::chosen::shared_type_as_enters(this, n)]
            }
            Rewrite::Choose(kind @ (ChosenKind::Anchor | ChosenKind::WordOfEach), _) => {
                let words = self.face.map_or(&[][..], |face| face.anchors);
                vec![super::super::chosen::of_words(this, kind, words)]
            }
            Rewrite::Choose(ChosenKind::Color, None) if self.chooses_color_word() => {
                vec![format!("as {this} enters, choose a color word")]
            }
            Rewrite::Choose(kind, None) => vec![super::super::chosen::as_enters(this, kind)],
            Rewrite::Choose(ChosenKind::Color, Some(&Filter::Not(&Filter::ColorWords(w)))) => {
                vec![super::super::chosen::as_enters_other_than(
                    this,
                    w.printed(),
                )]
            }
            // "As this enchantment enters, choose black or red".
            Rewrite::Choose(ChosenKind::Color, Some(&Filter::ColorWords(w))) => {
                let colors = super::super::chosen::one_of_colors(w.printed());
                vec![format!("as {this} enters, choose {colors}")]
            }
            Rewrite::ChooseNamesWithOpponent { among } => {
                let name = self.card_name_among(&among);
                vec![format!(
                    "as {this} enters, you and an opponent each choose {name}"
                )]
            }
            Rewrite::ChooseOpponentSecretly => {
                vec![format!("as {this} enters, secretly choose an opponent")]
            }
            Rewrite::ChooseByOpponent(kind) => {
                vec![super::super::chosen::as_enters_of_opponent(this, kind)]
            }
            Rewrite::ChooseRandomNumber { min, max } => {
                let choices = if max - min <= 5 {
                    let nums: Vec<String> = (min..=max).map(|n| n.to_string()).collect();
                    super::super::words::list(&nums, "or")
                } else {
                    format!("a number between {min} and {max}")
                };
                vec![format!("as {this} enters, choose {choices} at random")]
            }
            Rewrite::ChoosePermanent { among, optional } => {
                let kind = Kind::Permanent;
                let what = self.noun(*among, kind).singular(kind);
                if optional {
                    vec![format!("as {this} enters, you may choose a {what}")]
                } else {
                    let article = if self.is_one_of(among) {
                        "another"
                    } else {
                        "a"
                    };
                    vec![format!("as {this} enters, choose {article} {what}")]
                }
            }
            // "As this creature enters, choose a card type other than creature".
            Rewrite::Choose(ChosenKind::CardType, Some(among)) => {
                vec![format!(
                    "as {this} enters, choose {}",
                    card_type_among(among)
                )]
            }
            // "As this land enters, choose Elemental, Elf, or Goblin".
            Rewrite::Choose(ChosenKind::CreatureType | ChosenKind::BasicLandType, Some(among)) => {
                vec![format!(
                    "as {this} enters, choose {}",
                    creature_type_among(among)
                )]
            }
            // "As this creature enters, choose a nonland card name", as Meddling Mage says.
            Rewrite::Choose(_, Some(among)) => {
                let name = self.card_name_among(among);
                vec![format!("as {this} enters, choose {name}")]
            }
            _ => Vec::new(),
        }
    }
}
