//! Clauses written from an exile-until instruction and the instruction that follows it.

use super::super::Ctx;
use crate::effect::{Effect, ExileMatch, LibraryPosition, Objects, Players};

impl Ctx {
    /// "Exile cards until one shares a type with that spell, then put all cards exiled
    /// this way on the bottom of the library in a random order".
    pub(super) fn exile_until_then_bottom(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        if let [
            Effect::ExileUntil {
                player: Players::ThatPlayer,
                matching: ExileMatch::SharesTypeWithTriggeringSpell,
                when_found,
            },
            Effect::PutIntoLibrary {
                objects: Objects::Those,
                position: LibraryPosition::BottomRandom,
            },
        ] = effects
        {
            let mut clauses = self.exile_until_clauses(
                Players::ThatPlayer,
                ExileMatch::SharesTypeWithTriggeringSpell,
                when_found,
            );
            clauses.push(format!(
                "then they put all cards exiled with {} on the bottom of their library in a random order",
                self.this,
            ));
            return Some(clauses);
        }
        None
    }
}
