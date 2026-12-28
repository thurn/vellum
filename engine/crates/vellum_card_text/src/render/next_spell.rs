//! The wording of what is said of a player's next spell: "The next creature spell you cast this
//! turn can't be countered."

use super::Ctx;
use super::filters::{Kind, names_noncreatures};
use crate::continuous::When;
use crate::effect::{NextSpellFlash, Players, storm_spells};
use crate::{Filter, RuleChange};

impl Ctx {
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
