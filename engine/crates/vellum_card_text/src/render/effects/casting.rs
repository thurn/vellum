//! The words of instructions that let a player cast cards: "you may cast it without paying its mana cost".

use super::super::Ctx;
use crate::effect::Effect;

impl Ctx {
    /// The clauses of an instruction that lets a player cast cards.
    #[allow(clippy::too_many_lines)] // A line or two per instruction.
    pub(super) fn casting_clauses(&mut self, effect: &Effect) -> Vec<String> {
        match *effect {
            Effect::MayCastUpTo {
                player,
                cards,
                terms,
                max,
            } => self.cast_up_to(player, cards, *terms, max),
            Effect::GainGraveyardCast { objects, keyword } => {
                self.gain_graveyard_cast(objects, keyword)
            }
            Effect::PermitCast {
                player,
                cards,
                duration,
                terms,
            } => Self::play_those_under_yours(player, cards, duration, terms)
                .or_else(|| self.permit_special_cast(player, cards, duration, terms))
                .unwrap_or_else(|| self.permit_cast(player, cards, duration, terms)),
            Effect::PermitCastFreeFor {
                player,
                cards,
                duration,
                terms,
                free_for,
            } => self.permit_play_free_for(player, cards, duration, *terms, *free_for),
            Effect::MayCast {
                player,
                card,
                instead: Some(by),
                ..
            } => self.cast_by(player, card, by),
            Effect::MayCast {
                player,
                card,
                terms,
                free_below,
                copy,
                face,
                within_x,
                any_number,
                instead: None,
            } => self.may_cast(
                player, card, *terms, free_below, copy, face, within_x, any_number,
            ),
            _ => unreachable!("`effect_clauses` sends no other instruction here"),
        }
    }
}
