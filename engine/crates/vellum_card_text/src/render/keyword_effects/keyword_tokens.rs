//! The keyword actions that make tokens: populate, incubate and investigate.

use super::super::Ctx;
use crate::Filter;
use crate::TargetKind;
use crate::Types;
use crate::Zone;
use crate::effect::Amount;
use crate::effect::NumberRank;
use crate::effect::Objects;
use crate::effect::Players;
use crate::render::filters::Kind;
use crate::trigger::Act;
use crate::trigger::TriggerEvent;

impl Ctx {
    /// "Populate. (Create a token that's a copy of a creature token you control.)", and the
    /// bare verb for another player. "Populate. The token enters tapped and attacking" where
    /// `arrival` says how it enters.
    pub(super) fn populate(
        &mut self,
        player: Players,
        arrival: Option<&vellum_card::Arrival>,
    ) -> String {
        let clause = self.clause(player, ("populate", "populates"), |_| String::new());
        let clause = clause.trim_end().to_owned();
        if let Some(arrival) = arrival {
            let how = match (arrival.tapped, arrival.attacking) {
                (true, Some(_)) => "tapped and attacking",
                (false, Some(_)) => "attacking",
                (_, None) => "tapped",
            };
            return format!("{clause}. The token enters {how}");
        }
        if player != Players::You {
            return clause;
        }
        format!("{clause}. (Create a token that's a copy of a creature token you control.)")
    }

    /// "Incubate 2. (Create an Incubator token with two +1/+1 counters on it and "{2}:
    /// Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)": the count
    /// as a numeral, and in the reminder spelled out.
    pub(super) fn incubate(&mut self, player: Players, count: Amount) -> String {
        let exiled = self
            .exiled_this_way
            .clone()
            .filter(|_| count == Amount::ThatMany);
        let clause = self.clause(player, ("incubate", "incubates"), |c| match &exiled {
            Some(counted) => format!("X, where X is {counted}"),
            None => c.amount(count),
        });
        let counters = match (player, count) {
            (Players::You, Amount::Fixed(1)) => "a +1/+1 counter".to_owned(),
            (Players::You, Amount::Fixed(n)) => {
                format!("{} +1/+1 counters", crate::render::words::number(n))
            }
            (Players::You, _) => "X +1/+1 counters".to_owned(),
            _ => return clause,
        };
        format!(
            "{clause}. (Create an Incubator token with {counters} on it and \"{{2}}: Transform \
             this token.\" It transforms into a 0/0 Phyrexian artifact creature.)"
        )
    }

    /// "Investigate", "investigate twice", "each player investigates". The reminder text,
    /// "(Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")",
    /// ends the whole ability on the cards that print it, so the clause has none. One more in
    /// answer to an investigation is "an additional time".
    pub(in crate::render) fn investigate(&mut self, player: Players, count: u8) -> String {
        let again = self.trigger.is_some_and(|trigger| {
            matches!(trigger.event, TriggerEvent::Acts(acts) if acts.has(Act::Investigate))
        });
        self.clause(player, ("investigate", "investigates"), |_| match count {
            1 if again => "an additional time".to_owned(),
            1 => String::new(),
            2 => "twice".to_owned(),
            n => format!("{} times", crate::render::words::number(n)),
        })
    }

    /// "Investigate for each opponent who lost life this turn.", or "Investigate X times,
    /// where X is the total number of creatures those players control."
    pub(super) fn investigate_times(&mut self, player: Players, times: Amount) -> String {
        if let Some(clause) = self.investigate_for_their_creatures(player, times) {
            return clause;
        }
        let after = match times {
            Amount::PlayersWho(players, condition) => {
                format!("for each {}", self.players_who(players, *condition).0)
            }
            Amount::X => "X times".to_owned(),
            // "Investigate once for each nontoken attacking creature."
            Amount::Count(&crate::Objects::All {
                zone: crate::Zone::Battlefield,
                filter: filter @ crate::Filter::All(parts),
            }) if parts.contains(&crate::Filter::Attacking) => {
                let noun = self.noun(filter, Kind::Permanent);
                format!("once for each {}", noun.singular(Kind::Permanent))
            }
            Amount::NontokensExiledThisWay => {
                "for each nontoken permanent exiled this way".to_owned()
            }
            Amount::Plus(
                1,
                &Amount::PlayerCount(Players::WithNumber(NumberRank::Chose(place))),
            ) => {
                format!(
                    "X times, where X is one plus {}",
                    self.count_with_answer(place)
                )
            }
            _ => format!("X times, where X is {}", self.amount(times)),
        };
        self.clause(player, ("investigate", "investigates"), |_| after)
    }

    /// "Choose any number of target players. Investigate X times, where X is the total number
    /// of creatures those players control." The targets are named by nothing but the count.
    pub(super) fn investigate_for_their_creatures(
        &mut self,
        player: Players,
        times: Amount,
    ) -> Option<String> {
        let Amount::Count(&Objects::InZoneOf {
            zone: Zone::Battlefield,
            players: &Players::Target(spec),
            filter: Filter::Types(Types::CREATURE),
        }) = times
        else {
            return None;
        };
        let target = self.targets.get(spec.index())?;
        if target.count != u8::MAX || !matches!(target.kind, TargetKind::Player) {
            return None;
        }
        if let Some(named) = self.mentioned.get_mut(spec.index()) {
            *named = true;
        }
        let clause = self.clause(player, ("investigate", "investigates"), |_| {
            "X times, where X is the total number of creatures those players control".to_owned()
        });
        Some(format!("choose any number of target players. {clause}"))
    }
}
