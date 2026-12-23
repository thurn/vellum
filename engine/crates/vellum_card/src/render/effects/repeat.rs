//! The template of an instruction done again and again: "repeat this process".

use crate::effect::{Amount, Condition, Effect, Objects, Players, Stop};
use crate::render::Ctx;

impl Ctx {
    /// "... You may repeat this process any number of times", or "... If [condition], repeat
    /// this process": the body's clauses, then the one that says when it is done again.
    pub(super) fn repeat(&mut self, player: Players, body: &Effect, stop: Stop) -> Vec<String> {
        let mut clauses = self.effect(body);
        clauses.push(match stop {
            Stop::PlayerChooses => {
                let who = self.player(player);
                format!("{who} may repeat this process any number of times")
            }
            Stop::Unless(condition) => {
                format!("if {}, repeat this process", self.condition(*condition))
            }
            Stop::UnlessThen { condition, then } => {
                let condition = if let Condition::Is(Objects::Those, filter) = *condition
                    && matches!(
                        body,
                        Effect::Mill {
                            count: Amount::Fixed(1),
                            ..
                        } | Effect::Sequence([
                            ..,
                            Effect::Mill {
                                count: Amount::Fixed(1),
                                ..
                            }
                        ])
                    ) {
                    let kind = crate::render::filters::Kind::Card(None);
                    let card = self.noun(filter, kind).indefinite(kind);
                    format!("{card} was milled this way")
                } else {
                    self.condition(*condition)
                };
                let action = match (*body, *then) {
                    (
                        Effect::Reveal(Objects::LibraryTop {
                            players: &Players::You,
                            ..
                        }),
                        Effect::PutIntoGraveyard(Objects::Those),
                    ) => format!("put {} into your graveyard", self.objects(Objects::Those)),
                    _ => crate::render::words::list(&self.effect(then), "and"),
                };
                format!("if {condition}, {action} and repeat this process")
            }
        });
        clauses
    }
}
