//! The Mobilize keyword and its reminder text.

use super::Ctx;
use crate::ability::{Ability, Behavior};
use crate::characteristics::{Colors, Keywords, Subtype, Subtypes, Types};
use crate::effect::{
    Amount, Arrival, Attacking, Defenders, Effect, KeywordEffect, Objects, Players,
};
use crate::ids::TurnStep;
use crate::trigger::{Trigger, TriggerEvent};
use crate::words::SubtypeWords;
use crate::{AbilityIx, CardDef, Face};

/// The short Mobilize label for its attack trigger and the delayed sacrifice it creates.
pub fn mobilize_trigger_label(face: &Face, index: AbilityIx) -> Option<String> {
    let ability = face.abilities.get(index.index())?;
    let trigger = ability.trigger()?;
    let count = if trigger.delayed {
        face.abilities.iter().find_map(|source| {
            let (count, sacrifice, _) = mobilize_parts(source, Some(face))?;
            (sacrifice == Some(index)).then_some(count)
        })
    } else {
        mobilize_parts(ability, Some(face)).map(|(count, _, _)| count)
    }?;
    let count = printed_count(count);
    Some(format!("Mobilize {count}"))
}

/// The number of a Mobilize as the keyword prints it: a fixed one in digits, and "X" for one
/// that the game counts ([CR 702.181a]).
///
/// [CR 702.181a]: https://yawgatog.com/resources/magic-rules/#R702181a
fn printed_count(count: Amount) -> String {
    if let Amount::Fixed(n) = count {
        n.to_string()
    } else {
        "X".to_owned()
    }
}

fn mobilize_parts(
    ability: &Ability,
    face: Option<&Face>,
) -> Option<(Amount, Option<AbilityIx>, &'static CardDef)> {
    let (count, sacrifice, token) = match ability.body() {
        Behavior::Data(Effect::Sequence(
            [
                Effect::CreateTokens {
                    player: Players::You,
                    token,
                    count,
                    arrival:
                        Arrival {
                            tapped: true,
                            attacking: Some(Attacking::Players(Defenders::EachOpponent)),
                            counters: [],
                            attached_to: None,
                        },
                },
                Effect::Delay {
                    ability: sacrifice,
                    carrying: None,
                    object: Some(Objects::Those),
                    player: None,
                },
            ],
        )) => (*count, Some(*sacrifice), *token),
        Behavior::Data(Effect::Keyword(KeywordEffect::Mobilize { count, token })) => {
            (*count, None, *token)
        }
        _ => return None,
    };
    let warrior = token.faces.first()?;
    if !ability.trigger()?.is_this(TriggerEvent::Attacks)
        || ability.condition().is_some()
        || warrior.defined_colors() != Colors::RED
        || warrior.types != Types::CREATURE
        || warrior.subtypes != SubtypeWords::new(Subtypes::of(&[Subtype::Warrior]))
        || (warrior.power, warrior.toughness) != (Some(1), Some(1))
        || warrior.keywords != Keywords::NONE
        || !warrior.abilities.is_empty()
    {
        return None;
    }
    if let (Some(face), Some(sacrifice)) = (face, sacrifice) {
        let delayed = face.abilities.get(sacrifice.index())?;
        if !matches!(
            delayed.trigger(),
            Some(Trigger {
                event: TriggerEvent::Step(TurnStep::End),
                whose: Players::EachPlayer,
                delayed: true,
                next_turn: false,
                ..
            })
        ) || !matches!(
            delayed.body(),
            Behavior::Data(Effect::Sacrifice(Objects::CarriedYouControl))
        ) {
            return None;
        }
    }
    Some((count, sacrifice, token))
}

impl Ctx {
    pub(super) fn mobilize(&mut self, ability: &Ability, reminder: bool) -> Option<String> {
        let (count, _, token) = mobilize_parts(ability, self.face)?;
        let n = printed_count(count);
        let mut keyword = format!("Mobilize {n}");
        let mut created = count;
        if !matches!(count, Amount::Fixed(_)) {
            keyword.push_str(", where X is ");
            keyword.push_str(&self.amount(count));
            created = Amount::X;
        }
        if !reminder {
            return Some(keyword);
        }
        let warriors = self.tokens_with_adjectives(token, created, "tapped and attacking ");
        let object = if count == Amount::Fixed(1) {
            "it"
        } else {
            "them"
        };
        let stop = if matches!(count, Amount::Fixed(_)) {
            ""
        } else {
            "."
        };
        Some(format!(
            "{keyword}{stop} (Whenever this creature attacks, create {warriors}. \
             Sacrifice {object} at the beginning of the next end step.)"
        ))
    }
}
