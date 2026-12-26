//! Wording for a flip onto the battlefield.

use super::Ctx;
use super::filters::Kind;
use crate::{Effect, Objects, Regeneration, Throw};

impl Ctx {
    pub(super) fn throw(&mut self, throw: &Throw) -> Vec<String> {
        let mut clauses =
            vec!["flip it onto the battlefield from a height of at least one foot".to_owned()];
        let mut hit = match throw.hit {
            [
                Effect::Destroy {
                    objects: Objects::Those,
                    regeneration,
                },
            ] => {
                let noun = self
                    .noun(throw.onto, Kind::Permanent)
                    .plural(Kind::Permanent);
                let mut text = vec![format!("destroy all {noun} it touches")];
                if *regeneration == Regeneration::Forbidden {
                    text.push("they can't be regenerated".to_owned());
                }
                text
            }
            effects => self.sequence(effects),
        };
        if let Some(first) = hit.first_mut() {
            *first = format!(
                "if {} turns over completely at least once during the flip, {first}",
                self.this
            );
        }
        clauses.extend(hit);
        clauses
    }
}
