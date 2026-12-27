//! "For each opponent, ... up to one target card from that player's graveyard": what an ability
//! casts or puts onto the battlefield from each opponent's graveyard.

use super::Ctx;
use crate::effect::{Amount, CastTerms, Effect, Objects, PickLimit, Players};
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

    /// The "for each" lead and the target phrase of `cards`, where they are up to one card from
    /// each such player's graveyard.
    fn one_of_each_graveyard(&mut self, cards: Objects) -> Option<(&'static str, String)> {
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
