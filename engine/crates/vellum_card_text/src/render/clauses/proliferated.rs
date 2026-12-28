//! Sentences that start with a proliferate ([`Effect::Proliferate`]) and say more of it: that it is
//! done twice, or what happens to the permanents that got a counter.

use super::super::Ctx;
use super::super::filters::Kind;
use crate::Join;
use crate::effect::{Amount, Effect, Objects, PickLimit, Players};

impl Ctx {
    /// "Proliferate twice", or "Proliferate, then choose any number of permanents you control that
    /// had a counter put on them this way" and what happens to those.
    pub(super) fn proliferated(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        match effects {
            [Effect::Proliferate, Effect::Proliferate] => {
                let instruction = match self.next_join() {
                    Some(Join::Then) => "proliferate, then proliferate again",
                    _ => "proliferate twice",
                };
                Some(vec![instruction.to_owned()])
            }
            &[
                Effect::Proliferate,
                Effect::ChooseCards {
                    player: Players::You,
                    among: Objects::Matching(&Objects::Those, filter),
                    count: Amount::Fixed(u8::MAX),
                    limit: PickLimit::UpTo,
                    ..
                },
                Effect::PhaseOut(Objects::Those),
            ] => {
                let those = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
                Some(vec![
                    format!(
                        "proliferate, then choose any number of {those} that had a counter put on \
                         them this way"
                    ),
                    "those permanents phase out".to_owned(),
                ])
            }
            _ => None,
        }
    }
}
