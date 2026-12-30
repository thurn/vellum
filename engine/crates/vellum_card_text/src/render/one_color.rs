//! Mana "of any one color" that an effect adds, with who chooses the color and what the mana may
//! be spent on ([`OneColorTerms`]).

use super::Ctx;
use super::filters::Kind;
use super::words::{list, mana_set, number, symbol};
use crate::characteristics::Colors;
use crate::effect::{
    Amount, ColorChooser, Effect, KeptManaInColors, OneColorTerms, Players, TwoColorMana,
};
use crate::filter::Filter;
use crate::mana::{AlsoPays, ManaColor, ManaRestriction, ManaSet};
use vellum_card::ManaGain;

impl Ctx {
    /// "One mana of that color for each charge counter on this artifact", after "Choose a
    /// color", of a card that says so. `any_color` is whether all of it is one color of the
    /// five.
    pub(super) fn chosen_color_term(&mut self, amount: Amount, any_color: bool) -> Option<String> {
        let Amount::Counters(on, counter) = amount else {
            return None;
        };
        let chooses = (self.wording).is_some_and(|wording| wording.asks_to_choose_the_color());
        (any_color && chooses).then(|| {
            format!(
                "one mana of that color {}",
                self.for_each_counter(on, counter)
            )
        })
    }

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
            // "Add {U}, {R}, or {W}."
            (ColorChooser::Recipient, Amount::Fixed(n)) if terms.colors != Colors::ALL => {
                let mana = mana_set(ManaSet {
                    colors: terms.colors.0,
                    amount: n,
                });
                vec![self.clause(player, ("add", "adds"), |_| mana)]
            }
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
        if let Some(only) = terms.spent_only {
            let before = clauses.join(". ");
            clauses.push(self.spend_only_clause(only, &before));
        }
        clauses
    }

    /// "Add two mana of any one color and two mana of any other color."
    pub(super) fn add_two_colors(&mut self, mana: &TwoColorMana) -> Vec<String> {
        let (first, second) = (number(mana.first), number(mana.second));
        let mut clauses = vec![self.clause(mana.player, ("add", "adds"), |_| {
            format!("{first} mana of any one color and {second} mana of any other color")
        })];
        if let Some(only) = mana.spent_only {
            let before = clauses.join(". ");
            clauses.push(self.spend_only_clause(only, &before));
        }
        clauses
    }

    /// "Add {R}{R}. Spend this mana only to cast Room spells and unlock doors."
    pub(super) fn add_restricted_mana(
        &mut self,
        player: Players,
        kind: ManaColor,
        amount: Amount,
        spent_only: Option<&'static ManaRestriction>,
    ) -> Vec<String> {
        let mut clauses = self.add_mana_of_kind(player, kind, amount);
        if let Some(only) = spent_only {
            let before = clauses.join(". ");
            clauses.push(self.spend_only_clause(only, &before));
        }
        clauses
    }

    /// "Add that much mana in any combination of {R} and/or {G}. Until end of turn, you don't lose
    /// this mana as steps and phases end."
    pub(super) fn add_mana_kept_in_colors(&mut self, mana: KeptManaInColors) -> Vec<String> {
        let mut clauses = self.add_mana_in_combination(mana.player, mana.amount, mana.colors);
        clauses.push(super::abilities::firebending::kept_until(mana.until));
        clauses
    }

    /// "Add {C} for each artifact you control. This mana can't be spent to cast nonartifact
    /// spells. Until end of turn, you don't lose this mana as steps and phases end."
    pub(super) fn add_mana_kept_restricted(
        &mut self,
        player: Players,
        color: ManaColor,
        amount: Amount,
        until: crate::Duration,
        spent_only: &'static ManaRestriction,
    ) -> Vec<String> {
        let mut clauses = if let Amount::Count(objects) = amount {
            vec![self.clause(player, ("add", "adds"), |c| {
                format!("{} for each {}", symbol(color), c.one_of_counted(*objects))
            })]
        } else {
            self.add_mana_of_kind(player, color, amount)
        };
        if spent_only.also == AlsoPays::Everything && spent_only.rider.is_none() {
            let spells = self
                .noun(Filter::Not(&spent_only.cast), Kind::Spell)
                .plural(Kind::Spell);
            clauses.push(format!("this mana can't be spent to cast {spells}"));
        } else {
            let before = clauses.join(". ");
            clauses.push(self.spend_only_clause(spent_only, &before));
        }
        clauses.push(super::abilities::firebending::kept_until(until));
        clauses
    }

    /// "Add {R} or {G} for each Raccoon you control", "add two mana in any combination of {R}
    /// and/or {G}" or, of all five colors, "in any combination of colors".
    fn add_mana_in_combination(
        &mut self,
        player: Players,
        amount: Amount,
        colors: Colors,
    ) -> Vec<String> {
        if colors.0 == 0b1_1111 {
            let words = "in any combination of colors";
            return self.add_mana_with_color_choice(player, amount, words);
        }
        let symbols: Vec<String> = (ManaColor::ALL.iter().enumerate())
            .filter(|&(i, _)| colors.0 & (1 << i) != 0)
            .map(|(_, &color)| symbol(color).to_owned())
            .collect();
        if amount == Amount::DestroyedThisWay {
            let words = format!(
                "{} for each permanent destroyed this way",
                list(&symbols, "or")
            );
            vec![self.clause(player, ("add", "adds"), |_| words)]
        } else if let Amount::Count(objects) = amount {
            vec![self.clause(player, ("add", "adds"), |c| {
                let each = c.one_of_counted(*objects);
                format!("{} for each {each}", list(&symbols, "or"))
            })]
        } else if let Amount::Fixed(n) = amount {
            let words = format!(
                "{} mana in any combination of {}",
                number(n),
                list(&symbols, "and/or")
            );
            vec![self.clause(player, ("add", "adds"), |_| words)]
        } else {
            let words = format!("in any combination of {}", list(&symbols, "and/or"));
            self.add_mana_with_color_choice(player, amount, &words)
        }
    }

    /// [`vellum_card::ManaGain::InAnyCombination`] and its restricted form: "Add two mana in any
    /// combination of colors. Spend this mana only to cast Dragon spells."
    pub(super) fn add_combination(&mut self, effect: Effect) -> Vec<String> {
        match effect {
            Effect::Mana(ManaGain::InAnyCombination {
                player,
                amount,
                colors,
            }) => self.add_mana_in_combination(player, amount, colors),
            Effect::Mana(ManaGain::RestrictedCombination {
                player,
                amount,
                restriction,
            }) => {
                let all = crate::characteristics::Colors(0b1_1111);
                let mut clauses = self.add_mana_in_combination(player, amount, all);
                let before = clauses.join(". ");
                clauses.push(self.spend_only_clause(restriction, &before));
                clauses
            }
            Effect::Mana(ManaGain::KeptRestrictedCombination {
                player,
                amount,
                restriction,
            }) => {
                let mut clauses =
                    self.add_combination(Effect::Mana(ManaGain::RestrictedCombination {
                        player,
                        amount,
                        restriction,
                    }));
                let until = crate::Duration::EndOfTurn;
                clauses.push(super::abilities::firebending::kept_until(until));
                clauses
            }
            _ => unreachable!("only mana in any combination of colors"),
        }
    }

    /// "Add {R}{G}. Spend this mana only to cast creature spells or activate abilities of
    /// creatures.": one addition of mana of each of several kinds under one restriction.
    pub(super) fn add_restricted_kinds(&mut self, effects: &[Effect]) -> Option<String> {
        let restriction = effects.first()?.restricted_mana()?;
        let mut mana = String::new();
        for effect in effects {
            let &Effect::Mana(ManaGain::OfKind {
                player: Players::You,
                kind,
                amount: Amount::Fixed(n),
                spent_only: Some(only),
            }) = effect
            else {
                return None;
            };
            if !std::ptr::eq(only, restriction) {
                return None;
            }
            mana.push_str(&symbol(kind).repeat(usize::from(n)));
        }
        let add = self.clause(Players::You, ("add", "adds"), |_| mana);
        let only = self.spend_only(restriction, &add);
        Some(format!(
            "{add}. {}",
            only.strip_suffix('.').unwrap_or(&only)
        ))
    }

    /// What the mana may be spent on, as a clause after `before`, which adds it.
    fn spend_only_clause(&mut self, restriction: &'static ManaRestriction, before: &str) -> String {
        let sentence = self.spend_only(restriction, before);
        super::words::uncapitalized(sentence.strip_suffix('.').unwrap_or(&sentence))
    }
}
