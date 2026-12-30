//! "For each opponent, ... up to one target card from that player's graveyard": what an ability
//! casts or puts onto the battlefield from each opponent's graveyard. And "for each opponent, choose
//! a card that player owns".

use super::Ctx;
use super::filters::Kind;
use super::words::with_article;
use crate::effect::{
    Amount, CastTerms, ChoiceEffect, Effect, Objects, PickLimit, Players, PutOnto,
};
use crate::target::TargetKind;

impl Ctx {
    /// "For each opponent, you may cast up to one target instant or sorcery card from that
    /// player's graveyard without paying its mana cost. If a spell cast this way would be put into
    /// a graveyard, exile it instead."
    pub(super) fn cast_one_of_each_graveyard(
        &mut self,
        player: Players,
        cards: Objects,
        terms: CastTerms,
    ) -> Option<Vec<String>> {
        let (lead, chosen) = self.one_of_each_graveyard(cards)?;
        if !terms.free {
            return None;
        }
        self.may = true;
        let cast = self.clause(player, ("cast", "casts"), |_| {
            format!("{chosen} without paying its mana cost")
        });
        let mut clauses = vec![format!("{lead}{cast}")];
        if terms.exiled_instead {
            clauses.push(
                "if a spell cast this way would be put into a graveyard, exile it instead"
                    .to_owned(),
            );
        }
        Some(clauses)
    }

    /// "For each opponent, you may put up to one target creature card from that player's
    /// graveyard onto the battlefield under your control": a choice of any of those targets,
    /// then the ones chosen put there together.
    pub(super) fn put_one_of_each_graveyard(
        &mut self,
        choose: &Effect,
        next: &Effect,
    ) -> Option<String> {
        let (
            &Effect::ChooseCards {
                player: Players::You,
                among,
                count: Amount::Fixed(u8::MAX),
                limit: PickLimit::UpTo,
                ..
            },
            &Effect::PutOntoBattlefield(onto),
        ) = (choose, next)
        else {
            return None;
        };
        if *onto != crate::effect::build::onto_battlefield_under(Objects::Those, Players::You) {
            return None;
        }
        let (lead, chosen) = self.one_of_each_graveyard(among)?;
        self.may = true;
        let put = self.clause(Players::You, ("put", "puts"), |_| {
            format!("{chosen} onto the battlefield under your control")
        });
        Some(format!("{lead}{put}"))
    }

    /// "For each opponent who has three or more poison counters as you cast this spell, put up to
    /// one target creature card from that player's graveyard onto the battlefield under your
    /// control": every target chosen, with no further choice.
    pub(super) fn put_each_graveyard_target(&mut self, onto: &PutOnto) -> Option<String> {
        if *onto != crate::effect::build::onto_battlefield_under(onto.objects, Players::You) {
            return None;
        }
        let (lead, chosen) = self.one_of_each_graveyard(onto.objects)?;
        let put = self.clause(Players::You, ("put", "puts"), |_| {
            format!("{chosen} onto the battlefield under your control")
        });
        Some(format!("{lead}{put}"))
    }

    /// The "for each" lead and the target phrase of `cards`, where they are up to one card from
    /// each such player's graveyard.
    fn one_of_each_graveyard(&mut self, cards: Objects) -> Option<(String, String)> {
        let Objects::Target(n) = cards else {
            return None;
        };
        let spec = *self.targets.get(n.index())?;
        let lead = self.per_lead(cards);
        if lead.is_empty() || spec.kind != TargetKind::GraveyardCard || !spec.optional {
            return None;
        }
        Some((lead, self.target_phrase(spec)))
    }
}

impl Ctx {
    /// "For each opponent, choose a land card that player owns exiled this way."
    pub(super) fn choose_owned(&mut self, choice: &ChoiceEffect) -> String {
        let &ChoiceEffect::ChooseOwnedFrom {
            from,
            owners,
            filter,
        } = choice
        else {
            unreachable!("a choice for each owner");
        };
        // "Choose a permanent owned by the voter", for the player an instruction is done for.
        if owners == Players::ThatPlayer {
            let kind = Kind::Permanent;
            let permanent = self.noun(filter, kind).indefinite(kind);
            self.plural = false;
            return format!("choose {permanent} they own");
        }
        let who = if owners == Players::EachOpponent {
            "opponent"
        } else {
            "player"
        };
        let kind = Kind::Card(None);
        let card = with_article(&self.noun(filter, kind).singular(kind));
        let from = self.objects(from);
        let which = from.strip_prefix("cards ").unwrap_or(&from);
        self.plural = true;
        format!("for each {who}, choose {card} that player owns {which}")
    }

    /// What put the cards there, the same choice, and "you may play the chosen cards for as long as they remain exiled": the
    /// instruction after the choice calls them "the chosen cards", where it would say "the exiled cards".
    pub(super) fn owned_chosen_then_played(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            lead,
            Effect::Choice(choice @ ChoiceEffect::ChooseOwnedFrom { .. }),
            permit @ Effect::PermitCast {
                cards: Objects::Those,
                ..
            },
        ] = effects
        else {
            return None;
        };
        let mut clauses = self.effect(lead);
        clauses.push(self.choice(choice));
        let played = self.effect(permit);
        clauses.extend(
            played
                .into_iter()
                .map(|clause| clause.replacen("the exiled cards", "the chosen cards", 1)),
        );
        Some(clauses)
    }
}
