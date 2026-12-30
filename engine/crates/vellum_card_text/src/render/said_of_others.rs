//! Instructions that Oracle text says from another side than the definition: cards chosen from a
//! hand and what its player then does with them, a blocker's bonus that its attacker's trigger
//! gives, and tokens whose quoted ability speaks of their controller.

use super::Ctx;
use super::filters::Kind;
use super::words;
use crate::effect::{Effect, Objects, Players};
use crate::{Ability, Amount, Behavior, Filter, PickLimit, Subject, TriggerEvent, Types, Zone};

/// The whole hand of `players`.
fn hand(players: &'static Players) -> Objects {
    Objects::InZoneOf {
        zone: Zone::Hand,
        players,
        filter: Filter::Any,
    }
}

impl Ctx {
    /// The clauses of `effects` when they are one of these passages.
    pub(super) fn said_of_others(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        self.looked_hand_chosen_and_discarded(effects)
            .or_else(|| self.chosen_by_each_and_exiled(effects))
            .or_else(|| self.another_at_random(effects))
    }

    /// "Look at target player's hand and choose up to two cards from it. That player discards
    /// those cards".
    fn looked_hand_chosen_and_discarded(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            Effect::LookAt {
                player: Players::You,
                cards:
                    looked @ Objects::InZoneOf {
                        players: players @ &Players::Target(_),
                        ..
                    },
            },
            Effect::ChooseCards {
                player: Players::You,
                among,
                count,
                limit,
                ..
            },
            Effect::DiscardCards(Objects::Those),
        ] = effects
        else {
            return None;
        };
        if looked != hand(players) || among != looked {
            return None;
        }
        let cards = match (count, limit) {
            (Amount::X, PickLimit::Exactly) => "X cards".to_owned(),
            (Amount::Fixed(n @ 2..), PickLimit::Exactly) => format!("{} cards", words::number(n)),
            (Amount::Fixed(n @ 2..), PickLimit::UpTo) => {
                format!("up to {} cards", words::number(n))
            }
            _ => return None,
        };
        let whose = self.possessive(*players);
        let player = self.player(*players);
        Some(vec![
            format!("look at {whose} hand and choose {cards} from it"),
            format!("{player} discards those cards"),
        ])
    }

    /// "Each player exiles two cards from their hand": all choose before any card moves.
    fn chosen_by_each_and_exiled(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::ForEachPlayer {
                players: Players::EachPlayer,
                starting_with_you: false,
                effect:
                    Effect::ChooseCards {
                        player: Players::ThatPlayer,
                        among,
                        count: Amount::Fixed(count @ 2..),
                        limit: PickLimit::Exactly,
                        ..
                    },
            },
            Effect::Exile(Objects::Those),
        ] = effects
        else {
            return None;
        };
        (*among == hand(&Players::ThatPlayer)).then(|| {
            vec![format!(
                "each player exiles {} cards from their hand",
                words::number(*count)
            )]
        })
    }

    /// "Target player discards a card at random. Then that player discards another card at random
    /// unless they pay {1}".
    fn another_at_random(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            first @ Effect::DiscardAtRandom {
                player,
                count: Amount::Fixed(1),
            },
            second @ Effect::Unless {
                effect:
                    Effect::DiscardAtRandom {
                        player: again,
                        count: Amount::Fixed(1),
                    },
                player: payer,
                ..
            },
        ] = effects
        else {
            return None;
        };
        if again != player || payer != player {
            return None;
        }
        let mut clauses = self.effect(first);
        clauses.extend(self.effect(second).into_iter().map(|clause| {
            let clause = clause
                .replacen("a card at random", "another card at random", 1)
                .replacen("that player pays", "they pay", 1);
            format!("then {clause}")
        }));
        Some(clauses)
    }

    /// "Whenever a creature blocks a black or red creature, the blocking creature gets +1/+1
    /// until end of turn": the attacker's trigger on each blocker, whose instruction is about the
    /// blocker.
    pub(super) fn blocker_of_one_changed(&mut self, ability: &Ability) -> Option<Vec<String>> {
        let trigger = ability.trigger()?;
        let TriggerEvent::BecomesBlocked { by: Some(by) } = trigger.event else {
            return None;
        };
        let Subject::A(blocked) = trigger.subject else {
            return None;
        };
        let Behavior::Data(Effect::Modify {
            objects: Objects::TriggeredOn,
            ..
        }) = ability.body()
        else {
            return None;
        };
        if *by != Filter::Types(Types::CREATURE)
            || trigger.batched
            || trigger.delayed
            || trigger.until.is_some()
            || ability.condition().is_some()
        {
            return None;
        }
        let blocked = self
            .noun(blocked, Kind::Permanent)
            .indefinite(Kind::Permanent);
        let mut clauses = self.body(ability.body());
        let first = clauses.first_mut()?;
        *first = format!(
            "whenever a creature blocks {blocked}, {}",
            first.replacen("that creature", "the blocking creature", 1)
        );
        Some(clauses)
    }

    /// "Each player creates a green Elephant creature token. Those creatures have "..."": the
    /// quoted ability of a token each player creates, whose "your" is that token's controller.
    pub(super) fn tokens_of_each_with(&mut self, effect: &Effect) -> Option<Vec<String>> {
        let &Effect::ForEachPlayer {
            players: Players::EachPlayer,
            starting_with_you: false,
            effect:
                &create @ Effect::CreateTokens {
                    player: Players::ThatPlayer,
                    token,
                    count: Amount::Fixed(1),
                    ..
                },
        } = effect
        else {
            return None;
        };
        if !token.front().types.intersects(Types::CREATURE) {
            return None;
        }
        let said = self.effect(&create).join(". ");
        let (head, quoted) = said.split_once(" with \"")?;
        if !quoted.contains("in your graveyard") {
            return None;
        }
        let token = head.strip_prefix("that player creates ")?;
        let quoted = quoted.replacen("~'s", "this token's", 1).replacen(
            "in your graveyard",
            "in its controller's graveyard",
            1,
        );
        Some(vec![
            format!("each player creates {token}"),
            format!("those creatures have \"{}", words::capitalized(&quoted)),
        ])
    }
}
