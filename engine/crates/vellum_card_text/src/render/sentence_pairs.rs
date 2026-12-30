//! Sentences that Oracle text says of two instructions together.

use super::Ctx;
use crate::effect::{Effect, Objects, Players};
use crate::{Amount, Condition};

impl Ctx {
    /// "Look at the top card of target player's library. You may put it into their graveyard":
    /// the one card just looked at is "it", and its owner was just named.
    pub(super) fn may_bury_what_was_looked_at(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            look @ Effect::LookAt {
                cards:
                    looked @ Objects::LibraryTop {
                        players: Players::Target(_),
                        count: Amount::Fixed(1),
                    },
                ..
            },
            Effect::May {
                player: Players::You,
                effect,
            },
        ] = effects
        else {
            return None;
        };
        if !matches!(**effect, Effect::PutIntoGraveyard(put) if put == *looked) {
            return None;
        }
        let mut clauses = self.effect(look);
        clauses.push("you may put it into their graveyard".to_owned());
        Some(clauses)
    }

    /// "For each player who controlled a permanent destroyed this way, search your library for
    /// ... Put those cards onto the battlefield tapped, then shuffle." With no such player
    /// there is no search and no shuffle, which the condition around the search says.
    pub(super) fn searches_for_each_who_lost_one(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            destroy,
            Effect::If {
                condition: Condition::AnyWasControlledBy(Objects::Those, Players::EachPlayer),
                then: search @ Effect::Search { .. },
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        let mut clauses = self.effect(destroy);
        let mut searched = self.effect(search);
        let first = searched.first_mut()?;
        let bare = first.replacen(" for each player who controlled any of them", "", 1);
        if bare == *first {
            return None;
        }
        *first = format!("for each player who controlled a permanent destroyed this way, {bare}");
        clauses.append(&mut searched);
        Some(clauses)
    }
}
