//! Writing the joins and the "you" that a card records for its text ([`crate::Wording::joined`],
//! [`crate::Wording::says_you`]).

use super::Ctx;
use super::named::after_subject;
use crate::Join;
use crate::effect::{Effect, Objects};

impl Ctx {
    /// Whether the card's text names "you" for its controller's instructions.
    pub(super) fn names_you(&self) -> bool {
        // A card that lists the instructions that name "you" means those after "if you do"
        // too.
        let listed =
            (self.wording).is_some_and(|wording| wording.names_you_at(self.joins_written));
        listed
            || !self.after_if_you_do
                && (self.wording.is_some_and(|wording| wording.names_you())
                    || self.marked.is_some_and(|ability| ability.names_you()))
    }

    /// Whether the card's text leaves a join to the renderer or makes it with "and", so that
    /// the templates that join with "and" still hold. The join is the next one, or the one
    /// after `breaks` sentence breaks.
    pub(super) fn records_and_or_nothing(&self, breaks: usize) -> bool {
        self.recorded_join(self.joins_written + breaks)
            .is_none_or(|next| next == Join::And)
    }

    /// How the card's text makes the join at `n`, as its face or its ability records it.
    fn recorded_join(&self, n: usize) -> Option<Join> {
        (self.wording.and_then(|wording| wording.join(n)))
            .or_else(|| self.marked.and_then(|ability| ability.join(n)))
    }

    /// How the card's text makes the next join, counted in the order the text says them.
    pub(super) fn next_join(&mut self) -> Option<Join> {
        let join = self.recorded_join(self.joins_written);
        self.joins_written += 1;
        join
    }

    /// `added`, joined to the sentence before it, with the object called "it" where a
    /// triggered ability has already named it: "Whenever this creature attacks, create a
    /// token, then it deals 1 damage to any target."
    pub(super) fn joined_it(&self, added: String) -> String {
        match after_subject(&added, &self.this) {
            Some(rest) if self.trigger.is_some() => {
                format!("{} {rest}", self.naming(Objects::This, "it".to_owned()))
            }
            _ => added,
        }
    }

    /// Adds `added`, said of `effect`, to `sentence`, which ends with what `before` says, with
    /// "and". A subject both share is said once, and a third instruction makes a list:
    /// "mills two cards, draws two cards, and loses 2 life".
    pub(super) fn push_and(
        &self,
        sentence: &mut String,
        added: &str,
        before: Option<&Effect>,
        effect: &Effect,
        listed: bool,
    ) {
        let damages = matches!(
            (before, effect),
            (Some(Effect::DealDamage { .. }), Effect::DealDamage { .. })
        );
        let added = match added.split_once(" deals ") {
            Some((_, rest)) if damages => rest,
            _ => ["it", &self.this]
                .iter()
                .find_map(|subject| {
                    after_subject(added, subject)
                        .filter(|_| after_subject(sentence, subject).is_some())
                })
                .unwrap_or(added),
        };
        match sentence.rfind(" and ") {
            Some(at) if listed => {
                sentence.replace_range(at..at + " and ".len(), ", ");
                sentence.push_str(", and ");
            }
            _ => sentence.push_str(" and "),
        }
        sentence.push_str(added);
    }
}
