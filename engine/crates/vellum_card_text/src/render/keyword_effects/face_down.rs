//! Exiling and putting permanents onto the battlefield face down, and playing exiled cards.

use super::super::Ctx;
use crate::Duration;
use crate::effect::Amount;
use crate::effect::CastTerms;
use crate::effect::KeywordEffect;
use crate::effect::Objects;
use crate::effect::Players;

impl Ctx {
    /// "Exile those creatures in a face-down pile, shuffle that pile, then cloak them", which a
    /// choice of the creatures joins (`any_number_and`), and "return it to the battlefield face
    /// down under its owner's control" or "under your control".
    pub(super) fn put_face_down(&mut self, effect: &KeywordEffect) -> String {
        if let KeywordEffect::CloakShuffled(objects) = *effect {
            let what = self.objects(objects);
            return format!("exile {what} in a face-down pile, shuffle that pile, then cloak them");
        }
        if let KeywordEffect::ManifestShuffled(objects) = *effect {
            let what = self.objects(objects);
            return format!(
                "exile {what} in a face-down pile, shuffle that pile, then manifest those cards"
            );
        }
        let (objects, under, land) = match *effect {
            KeywordEffect::ReturnFaceDown(objects) => (objects, None, None),
            KeywordEffect::ReturnFaceDownUnder(objects, player) => (objects, Some(player), None),
            KeywordEffect::ReturnFaceDownLand { cards, subtype } => (cards, None, Some(subtype)),
            _ => unreachable!("an instruction that puts permanents onto the battlefield face down"),
        };
        let what = self.objects(objects);
        let plural = self.is_plural(objects);
        let whose = match under {
            Some(player) => self.possessive(player),
            None if plural => "their owners'".to_owned(),
            None => "its owner's".to_owned(),
        };
        let returned = format!("return {what} to the battlefield face down under {whose} control");
        match land {
            None => returned,
            Some(subtype) if plural => format!("{returned}. They're {} lands", subtype.name()),
            Some(subtype) => format!(
                "{returned}. It's {} land",
                crate::render::words::with_article(subtype.name())
            ),
        }
    }

    /// "Exile the top card of your library face down", and of another player's library "target
    /// opponent exiles the top X cards of their library face down".
    /// "Exile it and the top six cards of your library in a face-down pile. If you do, shuffle
    /// that pile and put it back on top of your library."
    pub(super) fn shuffle_into_top(&mut self, card: Objects, count: crate::Amount) -> Vec<String> {
        let card = self.objects(card);
        let count = self.count_of(count, "card", "cards");
        vec![
            format!("exile {card} and the top {count} of your library in a face-down pile"),
            "if you do, shuffle that pile and put it back on top of your library".to_owned(),
        ]
    }

    pub(in crate::render) fn exile_face_down(
        &mut self,
        effect: &KeywordEffect,
        objects: Objects,
    ) -> String {
        // "Look at target opponent's hand and exile those cards face down."
        if let KeywordEffect::ExileFaceDownSeenBy {
            cards:
                Objects::InZoneOf {
                    zone: crate::Zone::Hand,
                    players,
                    filter: crate::Filter::Any,
                },
            ..
        } = effect
        {
            self.plural = true;
            let hand = self.possessive(**players);
            return format!("look at {hand} hand and exile those cards face down");
        }
        let Objects::LibraryTop { players, .. } = objects else {
            return self.acts(("exile", "exiles"), objects, " face down");
        };
        let clause = self.clause(*players, ("exile", "exiles"), |c| {
            format!("{} face down", c.objects(objects))
        });
        self.plural = self.is_plural(objects);
        clause
    }

    /// "You may look at that card for as long as it remains exiled"
    /// ([`KeywordEffect::ExileFaceDownLinkedSeenBy`]), of the card or cards `that` names.
    pub(in crate::render) fn may_look_at_exiled(
        &mut self,
        viewer: Players,
        (that, remains): (&str, &str),
    ) -> String {
        let who = self.player(viewer);
        format!("{who} may look at {that} for as long as {remains} exiled")
    }

    /// "You may look at and play those cards for as long as they remain exiled. If you cast a spell
    /// this way, you may spend mana as though it were mana of any type to cast it.": the permission
    /// to play cards that the player may also look at ([`KeywordEffect::ExileFaceDownSeenBy`]).
    pub(in crate::render) fn look_at_and_play(
        &mut self,
        player: Players,
        count: Amount,
        duration: Duration,
        terms: CastTerms,
    ) -> Vec<String> {
        // "You may look at that card for as long as it remains exiled. You may play that card
        // without paying its mana cost for as long as Intet remains on the battlefield": the
        // permission to look outlasts the one to play, so each has its own sentence.
        if count == Amount::Fixed(1)
            && duration == Duration::WhileSource(crate::SourceBound::REMAINS)
            && player == Players::You
            && terms == CastTerms::PLAIN.free().played()
        {
            let this = self.this_word();
            return vec![
                "you may look at that card for as long as it remains exiled".to_owned(),
                format!(
                    "you may play that card without paying its mana cost for as long as {this} \
                     remains on the battlefield"
                ),
            ];
        }
        let mut clauses = self.permit_cast(player, Objects::Those, duration, terms);
        for clause in &mut clauses {
            *clause = clause
                .replacen(" play the exiled cards", " look at and play those cards", 1)
                .replacen(" cast the exiled cards", " look at and cast those cards", 1);
            if clause == "mana of any type can be spent to cast spells this way" {
                "if you cast a spell this way, you may spend mana as though it were mana of any \
                 type to cast it"
                    .clone_into(clause);
            }
        }
        clauses
    }
}
