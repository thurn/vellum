//! Instructions that share a subject across several actions.

use super::{Amount, Ctx, Effect, Filter, Kind, Objects, Players, Zone};
use crate::render::words::counted;
use crate::{Duration, Governed, TargetKind, Types, When};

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

    /// "Creatures controlled by that player or by that planeswalker's controller can't block this
    /// turn.": a player or planeswalker is targeted, so the ban is written for the targeted player
    /// and again for the target's controller, and only one of the two names anyone.
    pub(super) fn either_players_creatures_cant_block(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            Effect::ChangeRule {
                rule: of_player,
                duration: Duration::EndOfTurn,
            },
            Effect::ChangeRule {
                rule: of_controller,
                duration: Duration::EndOfTurn,
            },
        ] = effects
        else {
            return None;
        };
        let (Players::Target(who), Players::ControllerOf(Objects::Target(controlled))) =
            (of_player.players, of_controller.players)
        else {
            return None;
        };
        let (Governed::Block(_), Some(Filter::All(&[what, Filter::Whose(&Players::You)]))) =
            (of_player.what, of_player.what.started_group())
        else {
            return None;
        };
        let spec = self.targets.get(who.index())?;
        if who != controlled
            || !matches!(
                spec.kind,
                TargetKind::PermanentOrPlayer | TargetKind::PermanentOrOpponent
            )
            || spec.filter != Filter::Types(Types::PLANESWALKER)
            || !matches!(of_controller.what, Governed::Block(_))
            || of_player.what.started_group() != of_controller.what.started_group()
            || of_player.when != When::Never
            || of_controller.when != When::Never
        {
            return None;
        }
        let creatures = self.noun(what, Kind::Permanent).plural(Kind::Permanent);
        Some(vec![format!(
            "{creatures} controlled by that player or by that planeswalker's controller can't block \
             this turn"
        )])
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
