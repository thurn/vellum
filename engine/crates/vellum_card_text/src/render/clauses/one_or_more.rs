//! An optional payment of as many objects as its player likes, and the reflexive ability that has
//! up to that many targets: "you may discard one or more land cards. When you do, return up to that
//! many target ..." and "you may sacrifice X Foods. When you do, up to X target ...".

use super::super::Ctx;
use super::super::filters::Kind;
use crate::effect::{Amount, Condition, Effect, Objects, PickLimit, Players};
use crate::{Filter, Zone};

impl Ctx {
    /// The clauses of `effects` where they are a choice of any number of objects, their discard or
    /// sacrifice, and a reflexive ability that carries how many they were. Paying with none does
    /// not make that ability trigger, so Oracle text says "one or more", or "X" of a sacrifice.
    pub(super) fn one_or_more_then_reflexive(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            ref choose,
            act,
            reflexive @ Effect::Reflexive {
                condition: Some(Condition::Did),
                carrying: Some(&Amount::ThatMany),
                ..
            },
        ] = effects
        else {
            return None;
        };
        let (paid, targets) = match act {
            Effect::DiscardCards(Objects::Those) => {
                let kind = Kind::Card(Some(Zone::Hand));
                let cards = self.noun(several_of_hand(choose)?, kind).plural(kind);
                (format!("discard one or more {cards}"), None)
            }
            Effect::Sacrifice(Objects::Those) => {
                // A player sacrifices only what they control (see CR 701.21a), which goes unsaid.
                let what = self.several(several_controlled(choose)?, true);
                (format!("sacrifice X {what}"), Some("up to X "))
            }
            _ => return None,
        };
        self.plural = true;
        let mut clauses = vec![format!("you may {paid}")];
        clauses.extend(self.effect(&reflexive).into_iter().map(|clause| {
            targets.map_or(clause.clone(), |up_to| {
                clause.replacen("up to that many ", up_to, 1)
            })
        }));
        Some(clauses)
    }
}

/// The cards of your hand that `choose` lets you pick any number of.
const fn several_of_hand(choose: &Effect) -> Option<Filter> {
    if let Effect::Choose {
        player: Players::You,
        among:
            Objects::InZoneOf {
                zone: Zone::Hand,
                players: Players::You,
                filter,
            },
        prompt,
        optional: true,
        ..
    } = *choose
        && prompt.most == u16::MAX
    {
        Some(filter)
    } else {
        None
    }
}

/// The permanents that `choose` lets you pick any number of.
const fn several_controlled(choose: &Effect) -> Option<Objects> {
    if let Effect::ChooseCards {
        player: Players::You,
        among: among @ Objects::All {
            zone: Zone::Battlefield,
            ..
        },
        count: Amount::Fixed(u8::MAX),
        limit: PickLimit::UpTo,
        ..
    } = *choose
    {
        Some(among)
    } else {
        None
    }
}
