//! The tokens that instructions of a game's cards offer a choice of ([`ChoiceEffect::CreateOneOf`]),
//! numbered from 1 in the order the cards of the table name them, each once. The question which
//! token to create ([`Purpose::CreateTokenKind`]) offers those numbers, so an answer names its
//! token even where a permanent has the ability of another card.
//!
//! Implements: none. Indexes the game's token definitions for the choice of a token to create.
//!
//! [`ChoiceEffect::CreateOneOf`]: vellum_card::ChoiceEffect::CreateOneOf
//! [`Purpose::CreateTokenKind`]: vellum_card::Purpose::CreateTokenKind

use vellum_card::CardDef;

use super::GameTable;
use crate::ids::CardId;

/// The indices in `defs` of the tokens its cards offer a choice of: number `n` is the one at
/// `n - 1`. Every one is there, because the table refuses a card that creates a token it does not
/// list ([`super::listed`]).
pub(super) fn numbered(defs: &[&'static CardDef]) -> Vec<usize> {
    let mut found = Vec::new();
    for def in defs {
        def.offers_tokens(&mut |token| {
            let at = defs.iter().position(|d| std::ptr::eq(*d, token));
            if let Some(at) = at.filter(|at| !found.contains(at)) {
                found.push(at);
            }
        });
    }
    found
}

impl GameTable {
    /// The game index of the token that number `number` (from 1) names in a choice of a token to
    /// create, and its definition, if the game has it.
    #[cold]
    pub fn token_choice<C: CardId>(&self, number: u8) -> Option<(C, &'static CardDef)> {
        let nth = usize::from(number.checked_sub(1)?);
        let &index = self.token_choices.get(nth)?;
        Some((C::from_index(index), self.defs[index]))
    }

    /// The number (from 1) of `token` in a choice of a token to create, if a card of the game
    /// offers it.
    #[cold]
    pub fn token_choice_number(&self, token: &'static CardDef) -> Option<u8> {
        let mut choices = self.token_choices.iter();
        let nth = choices.position(|&index| std::ptr::eq(self.defs[index], token))?;
        u8::try_from(nth + 1).ok()
    }
}
