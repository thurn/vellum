//! Instructions that share a subject across several actions.

use super::{Amount, Ctx, Effect, Filter, Objects, Players, Zone};
use crate::render::words::counted;
use crate::{TargetKind, Types};

impl Ctx {
    /// A player or planeswalker can be targeted. Only one of the two player
    /// expressions names anyone, so say the two identical instructions once.
    pub(super) fn damage_then_losses(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            damage @ Effect::DealDamage { to, .. },
            Effect::Discard {
                player: Players::Target(ix),
                count: Amount::Fixed(cards),
            },
            Effect::Discard {
                player: Players::ControllerOf(Objects::Target(other)),
                count: Amount::Fixed(also),
            },
            Effect::SacrificeChosen {
                player: Players::Target(who),
                filter: Filter::Any,
                count: Amount::Fixed(permanents),
                distinct_types,
                other: false,
            },
            Effect::SacrificeChosen {
                player: Players::ControllerOf(Objects::Target(controller)),
                filter: Filter::Any,
                count: Amount::Fixed(rest),
                distinct_types: kinds,
                other: false,
            },
        ] = effects
        else {
            return None;
        };
        let spec = self.targets.get(ix.index())?;
        if *to != crate::Recipients::target(*ix)
            || spec.kind != TargetKind::PermanentOrPlayer
            || spec.filter != Filter::Types(Types::PLANESWALKER)
            || ix != other
            || ix != who
            || ix != controller
            || cards != also
            || permanents != rest
            || !distinct_types.is_empty()
            || !kinds.is_empty()
        {
            return None;
        }
        let mut clauses = self.effect(damage);
        let cards = counted(*cards, "card", "cards");
        let permanents = counted(*permanents, "permanent", "permanents");
        clauses.push(format!(
            "that player or that planeswalker's controller discards {cards}, then sacrifices {permanents} of their choice"
        ));
        Some(clauses)
    }

    /// Each opponent performs both actions. The controller then returns a card and draws.
    pub(super) fn opponents_then_you(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            sacrifice @ Effect::SacrificeChosen {
                player: Players::EachOpponent,
                ..
            },
            Effect::Discard {
                player: Players::EachOpponent,
                count: Amount::Fixed(cards),
            },
            Effect::Sequence(
                [
                    choose @ Effect::Choose {
                        player: Players::You,
                        among:
                            Objects::InZoneOf {
                                zone: Zone::Graveyard,
                                ..
                            },
                        optional: false,
                        ..
                    },
                    bounce,
                ],
            ),
            Effect::Draw {
                player: Players::You,
                count: Amount::Fixed(draw),
            },
        ] = effects
        else {
            return None;
        };
        let mut clauses = self.effect(sacrifice);
        let first = clauses.first_mut()?;
        first.push_str(", then discards ");
        first.push_str(&counted(*cards, "card", "cards"));
        self.state_you = true;
        let returned = self.chosen_return_to_hand(choose, bounce)?;
        clauses.push(format!(
            "{returned}, then draw {}",
            counted(*draw, "card", "cards")
        ));
        Some(clauses)
    }
}
