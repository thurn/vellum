//! "The next creature spell you cast this turn": the effects that wait for a player's next spell.

use super::Ctx;
use super::filters::{Kind, names_noncreatures};
use crate::effect::{NextSpellFlash, Players};
use crate::filter::Filter;

impl Ctx {
    /// "The next spell you cast this turn".
    pub(super) fn next_spell(&mut self, player: Players) -> String {
        self.next_spell_of(player, "spell")
    }

    /// "The next sorcery spell you cast this turn", with `spell` for what it calls the spell.
    fn next_spell_of(&mut self, player: Players, spell: &str) -> String {
        let who = self.player(player);
        let casts = if player == Players::You {
            "cast"
        } else {
            "casts"
        };
        format!("the next {spell} {who} {casts} this turn")
    }

    /// "The next creature spell you cast this turn can be cast as though it had flash. That spell
    /// can't be countered. That creature enters with an additional +1/+1 counter on it."
    pub(super) fn next_spell_may_flash(&mut self, next: NextSpellFlash) -> Vec<String> {
        let spells = *next.spells().unwrap_or(&Filter::Any);
        let spell = self.noun(spells, Kind::Spell).singular(Kind::Spell);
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

    /// "The next instant or sorcery spell you cast this turn can't be countered".
    pub(super) fn next_spell_protected(&mut self, player: Players, spells: Filter) -> String {
        let spell = self.noun(spells, Kind::Spell).singular(Kind::Spell);
        format!("{} can't be countered", self.next_spell_of(player, &spell))
    }
}
