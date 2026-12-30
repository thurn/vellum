//! The counters a player gets: energy, rad, poison and the rest.

use super::Ctx;
use crate::counter::CounterKind;
use crate::effect::{Amount, Players};

impl Ctx {
    /// "[Player] gets [count] [kind] counters" ([`crate::Effect::AddPlayerCounters`]).
    pub(in crate::render) fn player_gets_counters(
        &mut self,
        player: Players,
        kind: CounterKind,
        count: Amount,
    ) -> String {
        self.stated(player, ("get", "gets"), |c| match (kind, count) {
            (_, crate::Amount::Fixed(n)) => super::super::counter_payment(kind, n),
            // "You get that many {E}", of the number that set off the ability.
            (CounterKind::Energy, crate::Amount::Carried) if c.carried_as.is_none() => {
                "that many {E}".to_owned()
            }
            // "You get X {E}", and "an amount of {E} equal to" any other number.
            (CounterKind::Energy, crate::Amount::X) => "X {E}".to_owned(),
            (CounterKind::Energy, crate::Amount::ExcessDamage(_)) if c.excess_named => {
                "X {E}, where X is that excess damage".to_owned()
            }
            (CounterKind::Energy, count) => c.energy_counted(count),
            // "They get that many rad counters", of the damage that set off the ability.
            (_, crate::Amount::Carried) if c.carried_as.is_none() => {
                format!("that many {} counters", kind.name())
            }
            // "You get half X rad counters, rounded up."
            (
                _,
                crate::Amount::Half {
                    of: crate::Amount::X,
                    round_up,
                },
            ) => {
                let way = if round_up { "up" } else { "down" };
                format!("half X {} counters, rounded {way}", kind.name())
            }
            (_, crate::Amount::PlayersWho(players, condition)) => {
                let (one, _) = c.players_who(players, *condition);
                format!(
                    "{} for each {one}",
                    super::super::words::with_article(&format!("{} counter", kind.name()))
                )
            }
            (_, crate::Amount::Times(2, crate::Amount::Carried)) => {
                format!("twice that many {} counters", kind.name())
            }
            _ => c.quantity(count, &format!("{} counters", kind.name())),
        })
    }
}
