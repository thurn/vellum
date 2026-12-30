//! Permissions to play or cast cards from a library or a graveyard.

use super::super::Ctx;
use crate::continuous::Governed;
use crate::continuous::RuleChange;
use crate::continuous::When;

impl Ctx {
    /// Permissions to play or cast cards from a library or a graveyard.
    #[allow(
        clippy::too_many_lines,
        reason = "one arm for each rule a card may change"
    )]
    pub(super) fn library_or_graveyard_permission(
        &mut self,
        rule: &RuleChange,
        who: &str,
    ) -> String {
        match rule.what {
            Governed::ExtraLandPlays(n) => self.extra_lands(rule.players, who, n),
            Governed::PayLifeFromLibrary => self.life_from_library(rule.players, who),
            Governed::PlayLandsFrom(zone) | Governed::PlayMatchingLandsFrom { zone, .. } => {
                super::steps::play_lands_from(self, who, rule, zone)
            }
            // "You may cast creature spells from the top of your library."
            Governed::CastFromLibraryTop { spells, pay_life } => {
                let text = self.cast_from_library_top(rule.players, spells, pay_life);
                if rule.when == When::AsInstant {
                    format!(
                        "{text}. If {who} cast a spell this way, {who} may cast it as though it had flash"
                    )
                } else {
                    text
                }
            }
            what @ (Governed::CastFromLibraryTopOnceEachTurn { .. }
            | Governed::PlayFromLibraryTopOnceEachTurn { .. }
            | Governed::CastFromLibraryTopWithHaste(_)
            | Governed::CastFromLibraryTopWithParts { .. }) => {
                self.cast_from_library_top_with_more(rule.players, what)
            }
            Governed::CastTopWithCounter { spells, counter } => {
                let text = self.cast_from_library_top(rule.players, spells, false);
                format!(
                    "{text}{}",
                    crate::render::plays::with_added_counter(counter)
                )
            }
            Governed::PlotFromLibraryTop => {
                let whose = self.possessive(rule.players);
                format!(
                    "the top card of {whose} library has plot. The plot cost is equal to its mana \
                     cost. {} may plot nonland cards from the top of {whose} library",
                    crate::render::words::capitalized(who)
                )
            }
            Governed::CastFromGraveyard { .. }
            | Governed::CastOnceFromGraveyard { .. }
            | Governed::CastFromOwnGraveyardExiling(_)
            | Governed::CastTopOfOwnGraveyardExiling(_)
            | Governed::CastFromGraveyardForLife(_)
            | Governed::CastFromAnyGraveyard { .. } => {
                self.cast_from_graveyard_rule(rule.players, rule.what)
            }
            Governed::CastOnceFromGraveyardOf { player, filter } => {
                self.cast_once_from_graveyard_of(rule.players, player, filter)
            }
            _ => unreachable!("a rule of another group"),
        }
    }
}
