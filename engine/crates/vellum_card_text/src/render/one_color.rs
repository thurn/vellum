//! Mana "of any one color" that an effect adds, with who chooses the color and what the mana may
//! be spent on ([`OneColorTerms`]).

use super::Ctx;
use super::words::number;
use crate::effect::{Amount, ColorChooser, OneColorTerms, Players};

impl Ctx {
    /// "Add four mana of any one color. Spend this mana only to activate abilities." or
    /// "Choose a color. Target player adds three mana of the chosen color for each artifact
    /// sacrificed this way."
    pub(super) fn add_mana_of_one_color(
        &mut self,
        player: Players,
        amount: Amount,
        terms: OneColorTerms,
    ) -> Vec<String> {
        let mut clauses = match (terms.chooser, amount) {
            (ColorChooser::Recipient, _) => {
                self.add_mana_with_color_choice(player, amount, "of any one color")
            }
            (ColorChooser::You, Amount::Times(n, Amount::Count(objects))) => vec![
                "choose a color".to_owned(),
                self.clause(player, ("add", "adds"), |c| {
                    let each = c.one_of_counted(**objects);
                    format!("{} mana of the chosen color for each {each}", number(n))
                }),
            ],
            (ColorChooser::You, _) => {
                let mut clauses = vec!["choose a color".to_owned()];
                clauses.extend(self.add_mana_with_color_choice(
                    player,
                    amount,
                    "of the chosen color",
                ));
                clauses
            }
        };
        if let Some(until) = terms.kept {
            clauses.push(super::abilities::firebending::kept_until(until));
        }
        if let Some(restriction) = terms.spent_only {
            let sentence = self.spend_only(restriction, &clauses.join(". "));
            let clause = sentence.strip_suffix('.').unwrap_or(&sentence);
            clauses.push(super::words::uncapitalized(clause));
        }
        clauses
    }
}
