//! Rendering for face-down and `CastFace::Played` spell offers.

use super::Ctx;
use crate::effect::{CastFace, CastTerms, Objects, Players};

impl Ctx {
    /// "You may choose a creature card in your hand whose mana cost could be paid by some
    /// amount of, or all of, the mana you spent on {X}. If you do, you may cast that card face
    /// down as a 2/2 creature spell without paying its mana cost", and the replacement effect
    /// of the permanent that spell becomes. Or "you may play [card]" ([`CastFace::Played`]).
    pub(super) fn cast_face_down(
        &mut self,
        player: Players,
        card: Objects,
        free: bool,
        face: CastFace,
        within_x: bool,
    ) -> Vec<String> {
        let mut clauses = Vec::new();
        let it = if within_x {
            let what = self.one_of(card);
            let whose = format!(
                "{what} whose mana cost could be paid by some amount of, or all of, the mana \
                 you spent on {{X}}"
            );
            self.may = true;
            clauses.push(self.clause(player, ("choose", "chooses"), |_| whose));
            let they = if self.player(player) == "you" {
                "you"
            } else {
                "they"
            };
            format!("if {they} do, {they} may cast that card")
        } else if face == CastFace::Played {
            // "You may play the exiled card", as hideaway's lands say of the card hidden with
            // them.
            self.may = true;
            let what = if card == Objects::ExiledWithThis {
                "the exiled card".to_owned()
            } else {
                self.objects(card)
            };
            self.clause(player, ("play", "plays"), |_| what)
        } else {
            self.may = true;
            let what = self.objects(card);
            self.clause(player, ("cast", "casts"), |_| what)
        };
        let down = match face {
            CastFace::Up | CastFace::Played => "",
            CastFace::DownTurnedUpWhenUsed => " face down as a 2/2 creature spell",
            CastFace::Transformed => " transformed",
        };
        let free = if free {
            " without paying its mana cost"
        } else {
            ""
        };
        clauses.push(format!("{it}{down}{free}"));
        if face == CastFace::DownTurnedUpWhenUsed {
            clauses.push(
                "if the creature that spell becomes as it resolves has not been turned face up \
                 and would assign or deal damage, be dealt damage, or become tapped, instead \
                 it's turned face up and assigns or deals damage, is dealt damage, or becomes \
                 tapped"
                    .to_owned(),
            );
        }
        clauses
    }

    /// "The player plays that card if able. While doing so, the player can activate mana abilities
    /// only if they're from lands that player controls and only if mana they produce is spent to
    /// activate other mana abilities of lands the player controls and/or to play that card"
    /// ([`CastTerms::mana_only_from_lands`]).
    pub(super) fn plays_with_lands_mana(
        &mut self,
        player: Players,
        card: Objects,
        terms: CastTerms,
    ) -> Vec<String> {
        self.may = !terms.mandatory;
        let able = if terms.mandatory { " if able" } else { "" };
        let what = if card == Objects::Those {
            "that card".to_owned()
        } else {
            self.objects(card)
        };
        let plays = self.clause(player, ("play", "plays"), |_| format!("{what}{able}"));
        vec![
            plays.replacen("that player", "the player", 1),
            "while doing so, the player can activate mana abilities only if they're from lands \
             that player controls and only if mana they produce is spent to activate other mana \
             abilities of lands the player controls and/or to play that card"
                .to_owned(),
        ]
    }
}
