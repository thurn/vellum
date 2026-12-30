//! The wording of what is said of a player's next spell: "The next creature spell you cast this
//! turn can't be countered."

use super::Ctx;
use super::filters::{Kind, names_noncreatures};
use crate::continuous::When;
use crate::effect::{
    Amount, NextSpellEffect, NextSpellFlash, Players, free_spells, names_chosen_card_type,
    storm_spells,
};
use crate::{Filter, RuleChange};

impl Ctx {
    /// The clauses a [`NextSpellEffect`] says.
    pub(super) fn next_spell_effect(&mut self, effect: NextSpellEffect) -> Vec<String> {
        match effect {
            NextSpellEffect::NextSpellCantBeCountered(player) => {
                vec![format!("{} can't be countered", self.next_spell(player))]
            }
            NextSpellEffect::NextSpellHas(player, keyword) => {
                let name = crate::continuous::payment_keyword(keyword);
                vec![format!("{} has {name}", self.next_spell(player))]
            }
            NextSpellEffect::NextSpellCostsLess(player, less) => {
                let less = super::words::mana_text(crate::ManaCost::generic(less));
                vec![format!(
                    "{} costs {less} less to cast",
                    self.next_spell(player)
                )]
            }
            NextSpellEffect::NextSpellFree(player, free) => {
                // "The next spell you cast this turn of the chosen type".
                if names_chosen_card_type(free) {
                    let next = self.next_spell_of(player, "spell");
                    return vec![format!(
                        "{next} of the chosen type can be cast without paying its mana cost"
                    )];
                }
                let spells = *free_spells(free).unwrap_or(&Filter::Any);
                let spell = self.noun(spells, Kind::Spell).singular(Kind::Spell);
                let next = self.next_spell_of(player, &spell);
                vec![format!("{next} can be cast without paying its mana cost")]
            }
            NextSpellEffect::NextSpellHasStorm(player, mark) => {
                self.next_spell_has_storm(player, mark)
            }
            NextSpellEffect::NextSpellMayFlash(next) => self.next_spell_may_flash(next),
            NextSpellEffect::NextSpellReduction(amount) => self.next_spell_reduction(amount),
            NextSpellEffect::NextSpellLifeCost => vec![
                "rather than pay the mana cost of the next spell you cast this turn, you may pay \
                 life equal to that spell's mana value"
                    .to_owned(),
            ],
            NextSpellEffect::NextSpellCascade(spells) => {
                let spell = self.noun(spells, Kind::Spell).singular(Kind::Spell);
                vec![format!(
                    "{} has cascade",
                    self.next_spell_of(Players::You, &spell)
                )]
            }
            NextSpellEffect::NextCascadeFor(player) => {
                let who = match self.player(player) {
                    who if who == "that player" => "they cast".to_owned(),
                    who if who == "you" => "you cast".to_owned(),
                    who => format!("{who} casts"),
                };
                vec![format!("the next spell {who} this turn has cascade")]
            }
        }
    }

    /// "The next spell you cast this turn costs {1} less to cast for each counter removed this
    /// way" or "... costs {X} less to cast, where X is ...".
    fn next_spell_reduction(&mut self, amount: Amount) -> Vec<String> {
        if amount == Amount::ThatMany {
            vec![
                "the next spell you cast this turn costs {1} less to cast for each counter \
                 removed this way"
                    .to_owned(),
            ]
        } else {
            let expr = self.amount(amount);
            vec![format!(
                "the next spell you cast this turn costs {{X}} less to cast, where X is {expr}"
            )]
        }
    }
    /// "The next spell you cast this turn".
    pub(super) fn next_spell(&mut self, player: Players) -> String {
        self.next_spell_of(player, "spell")
    }

    /// "The next sorcery spell you cast this turn", with `spell` for what it calls the spell.
    pub(super) fn next_spell_of(&mut self, player: Players, spell: &str) -> String {
        let who = self.player(player);
        let casts = if player == Players::You {
            "cast"
        } else {
            "casts"
        };
        format!("the next {spell} {who} {casts} this turn")
    }

    /// "The next instant or sorcery spell you cast this turn has storm".
    pub(super) fn next_spell_has_storm(
        &mut self,
        player: Players,
        mark: &'static RuleChange,
    ) -> Vec<String> {
        let spells = *storm_spells(mark).unwrap_or(&Filter::Any);
        let spell = self.noun(spells, Kind::Spell).singular(Kind::Spell);
        vec![format!("{} has storm", self.next_spell_of(player, &spell))]
    }

    /// "The next creature spell you cast this turn can be cast as though it had flash. That spell
    /// can't be countered. That creature enters with an additional +1/+1 counter on it."
    pub(super) fn next_spell_may_flash(&mut self, next: NextSpellFlash) -> Vec<String> {
        let spells = *next.spells().unwrap_or(&Filter::Any);
        let spell = self.noun(spells, Kind::Spell).singular(Kind::Spell);
        if next.flash.when == When::AsUsual {
            return vec![format!(
                "{} can't be countered",
                self.next_spell_of(next.players, &spell)
            )];
        }
        let mut clauses = vec![format!(
            "{} can be cast as though it had flash",
            self.next_spell_of(next.players, &spell)
        )];
        if next.cant_be_countered {
            clauses.push("that spell can't be countered".to_owned());
        }
        if let Some(counter) = next.enters_with {
            let what = if names_noncreatures(&spells) == Some(false) {
                "that creature"
            } else {
                "that permanent"
            };
            clauses.push(format!(
                "{what} enters with an additional {} counter on it",
                counter.name()
            ));
        }
        clauses
    }
}
