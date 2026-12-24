//! What the instruction before did, where an amount after it counts that: "life equal to the
//! life lost this way", "for each creature card put into a graveyard this way".

use super::Ctx;
use super::filters::Kind;
use crate::effect::{Amount, Objects, Players};
use crate::filter::Filter;
use crate::{Arrival, CardDef, Zone};

impl Ctx {
    /// What a [`Amount::ThatMany`] of life gained is for, after a loss of life or a destruction
    /// of every permanent of a kind.
    pub(super) fn life_cause(&mut self) -> Option<String> {
        if let Some(noun) = self.destroyed_this_way.take() {
            return Some(format!("1 life for each {noun} destroyed this way"));
        }
        std::mem::take(&mut self.lost_this_way)
            .then(|| "life equal to the life lost this way".to_owned())
    }

    /// Records the kind of permanent a destruction of every one of them names.
    pub(super) fn note_destroyed(&mut self, objects: Objects) {
        self.lost_this_way = false;
        self.destroyed_this_way = None;
        if let Objects::All {
            zone: Zone::Battlefield,
            filter,
        } = objects
        {
            let noun = self.noun(filter, Kind::Permanent);
            self.destroyed_this_way = Some(noun.singular(Kind::Permanent));
        }
    }

    /// "For each creature card put into a graveyard this way, you create a tapped 2/2 black
    /// Zombie creature token", of tokens counted from the cards a mill moved.
    pub(super) fn tokens_for_milled(
        &mut self,
        player: Players,
        token: &'static CardDef,
        count: Amount,
        arrival: Arrival,
    ) -> Option<String> {
        let Amount::Count(&Objects::Matching(&Objects::Those, filter)) = count else {
            return None;
        };
        let Filter::All(&[filter, Filter::InZone(Zone::Graveyard)]) = filter else {
            return None;
        };
        if player != Players::You || self.done_this_way != Some("milled") {
            return None;
        }
        let kind = Kind::Card(None);
        let card = self.noun(filter, kind).singular(kind);
        let token = self.created_tokens(token, Amount::Fixed(1), arrival);
        Some(format!(
            "for each {card} put into a graveyard this way, you create {token}"
        ))
    }

    /// "Any opponent may sacrifice a creature of their choice. If a player does, ...": each
    /// opponent may in turn, and what follows happens once if any did.
    pub(super) fn any_opponent_may(
        &mut self,
        each: &crate::Effect,
        then: &crate::Effect,
    ) -> Option<String> {
        use crate::effect::{Comparison, Condition, Effect};
        let (
            &Effect::ForEachPlayer {
                players: Players::EachOpponent,
                starting_with_you: false,
                effect:
                    &Effect::May {
                        player: Players::ThatPlayer,
                        effect: sacrifice @ &Effect::SacrificeChosen { .. },
                    },
            },
            &Effect::If {
                condition:
                    Condition::Compare(
                        Amount::ThoseOf(Players::EachOpponent),
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    ),
                then,
                otherwise: None,
            },
        ) = (each, then)
        else {
            return None;
        };
        let offered = self.effect(sacrifice).join(", then ");
        let offered = offered.strip_prefix("that player sacrifices ")?.to_owned();
        let outcome = self.effect(then).join(" and ");
        self.sacrificed = None;
        Some(format!(
            "any opponent may sacrifice {offered}. If a player does, {outcome}"
        ))
    }

    /// "An opponent gains control of this artifact": the choice of the opponent and the change
    /// of control are one sentence.
    pub(super) fn opponent_gains_control(
        &mut self,
        choose: &crate::Effect,
        modify: &crate::Effect,
    ) -> Option<String> {
        use crate::{ChosenKind, Duration, effect::Effect};
        let (
            &Effect::ChooseValue {
                player: Players::You,
                kind: ChosenKind::Opponent,
                among: None,
            },
            &Effect::Modify {
                objects,
                modifications: &[crate::Modification::ControlBy(&Players::Chosen)],
                duration: Duration::Indefinite,
                ..
            },
        ) = (choose, modify)
        else {
            return None;
        };
        let what = self.objects(objects);
        Some(format!("an opponent gains control of {what}"))
    }

    /// The players whose whole hands a discard empties: "each player discards their hand".
    pub(super) fn whole_hands(cards: Objects) -> Option<Players> {
        if let Objects::InZoneOf {
            zone: Zone::Hand,
            players: &players @ (Players::EachPlayer | Players::EachOpponent),
            filter: Filter::Any,
        } = cards
        {
            Some(players)
        } else {
            None
        }
    }
}
