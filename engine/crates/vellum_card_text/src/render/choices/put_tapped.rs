//! Renderer for [`ChoiceEffect::PutTappedFromEither`].

use crate::effect::Players;
use crate::filter::Filter;
use crate::ids::{Zone, ZoneSet};
use crate::render::filters::Kind;
use crate::render::words::{list, with_article};
use crate::render::Ctx;

impl Ctx {
    /// "You may put a land card from your hand or graveyard onto the battlefield tapped"
    /// ([`ChoiceEffect::PutTappedFromEither`](crate::effect::ChoiceEffect::PutTappedFromEither)).
    pub(super) fn puts_tapped_from_either(
        &mut self,
        player: Players,
        filter: Filter,
        zones: ZoneSet,
    ) -> String {
        let who = self.player(player);
        let (lead, whose) = if player == Players::You {
            ("you may put".to_owned(), "your")
        } else {
            (format!("{who} may put"), "their")
        };
        let card = with_article(
            &self
                .noun(filter, Kind::Card(None))
                .singular(Kind::Card(None)),
        );
        let names: Vec<String> = [(Zone::Hand, "hand"), (Zone::Graveyard, "graveyard")]
            .into_iter()
            .filter(|&(zone, _)| zones.contains(zone))
            .map(|(_, name)| name.to_owned())
            .collect();
        format!(
            "{lead} {card} from {whose} {} onto the battlefield tapped",
            list(&names, "or")
        )
    }
}
