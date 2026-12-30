//! Two players each choosing a card for the same instruction: "choose a creature card in an
//! opponent's graveyard, then that player chooses a creature card in your graveyard".

use super::Ctx;
use super::filters::Kind;
use crate::effect::{Effect, Objects, Players};
use crate::ids::Zone;

impl Ctx {
    /// Dawnbreak Reclaimer's passage. With no card in an opponent's graveyard it chooses the
    /// opponent instead, which the printed sentence leaves to its ruling.
    pub(super) fn owner_answers_with_yours(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::If {
                then: &Effect::Sequence(&[first, Effect::ForEachObject { effect, .. }]),
                otherwise: Some(_),
                ..
            },
        ] = *effects
        else {
            return None;
        };
        let Effect::Choose {
            player: Players::You,
            among:
                Objects::InZoneOf {
                    zone: Zone::Graveyard,
                    players: &Players::EachOpponent,
                    filter: theirs,
                },
            ..
        } = first
        else {
            return None;
        };
        let &Effect::Sequence(
            &[
                Effect::Choose {
                    player: Players::OwnerOf(Objects::Each),
                    among:
                        Objects::InZoneOf {
                            zone: Zone::Graveyard,
                            players: &Players::You,
                            filter: yours,
                        },
                    ..
                },
                Effect::May {
                    player: Players::You,
                    effect: &Effect::PutOntoBattlefield(_),
                },
            ],
        ) = effect
        else {
            return None;
        };
        let kind = Kind::Card(None);
        let theirs = self.noun(theirs, kind).indefinite(kind);
        let yours = self.noun(yours, kind).indefinite(kind);
        Some(vec![
            format!(
                "choose {theirs} in an opponent's graveyard, then that player chooses {yours} in \
                 your graveyard"
            ),
            "you may return those cards to the battlefield under their owners' control".to_owned(),
        ])
    }
}
