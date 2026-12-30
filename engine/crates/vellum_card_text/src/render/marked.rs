//! The words a card records for its own text ([`crate::Wording`]) where Oracle says one thing
//! two ways: of each member of a group or all of them, "a counter" or "counters", "your hand"
//! or "its owner's hand". A card with no mark reads as before.

use super::Ctx;
use crate::effect::Objects;
use crate::filter::Filter;
use crate::{CounterKind, DamageMatch, Zone};

impl Ctx {
    /// Whether the text speaks of a group one member at a time ([`crate::Wording::says_each`]).
    pub(super) fn says_each(&self) -> bool {
        self.wording.is_some_and(|wording| wording.names_each())
    }

    /// Whether the card says [`Wording::says_losses_last`](crate::Wording).
    pub(super) fn says_losses_last(&self) -> bool {
        self.wording
            .is_some_and(|wording| wording.names_losses_last())
    }

    /// Whether the card says [`Wording::says_others_together`](crate::Wording).
    pub(super) fn says_others_together(&self) -> bool {
        self.wording
            .is_some_and(|wording| wording.names_others_together())
    }

    /// Whether the card says [`Wording::says_yours_attack`](crate::Wording).
    pub(super) fn says_yours_attack(&self) -> bool {
        self.wording
            .is_some_and(|wording| wording.names_yours_attack())
    }

    /// Whether the card says [`Wording::says_target_first`](crate::Wording).
    pub(super) fn says_target_first(&self) -> bool {
        self.wording
            .is_some_and(|wording| wording.chooses_target_first())
    }

    /// `said`, the words for every object `filter` accepts. One at a time, a creature lacking a
    /// kind of counter is "without a +1/+1 counter on it".
    pub(super) fn said_one_at_a_time(&self, filter: Filter, said: String) -> String {
        match lacked_counter(filter) {
            Some(kind) if self.says_each() => {
                let name = kind.name();
                said.replace(
                    &format!("with no {name} counters on it"),
                    &format!("without a {name} counter on it"),
                )
            }
            _ => said,
        }
    }

    /// `said`, the words for a target that may be several: "creature cards each with mana value
    /// 3 or less".
    pub(super) fn each_of_the_targets(&self, several: bool, said: String) -> String {
        if several && self.says_each() {
            said.replacen(" with mana value ", " each with mana value ", 1)
        } else {
            said
        }
    }

    /// What was on a permanent that had a counter of any kind: "counters", or "a counter"
    /// ([`crate::Wording::says_a_counter`]).
    pub(super) fn any_counter_had(&self) -> &'static str {
        if self
            .wording
            .is_some_and(|wording| wording.names_a_counter())
        {
            "a counter"
        } else {
            "counters"
        }
    }

    /// Whether the text says "create a number of tokens equal to" a count of counters, where
    /// another card says "create a token for each" ([`crate::Wording::says_number_of`]).
    pub(super) fn says_number_of(&self) -> bool {
        self.wording
            .is_some_and(|wording| wording.names_the_number())
    }

    /// Whether the text says "for each quest counter among permanents you control", where another
    /// card says "on" ([`crate::Wording::says_among`]).
    pub(super) fn says_among(&self) -> bool {
        self.wording.is_some_and(|wording| wording.names_among())
    }

    /// "Return this card to your hand", said of the card a permanent of yours became
    /// ([`crate::Wording::says_your_hand`]).
    pub(super) fn returns_to_your_hand(&mut self, objects: Objects) -> Option<String> {
        if let Some(said) = self.own_exiled_with_counters(objects) {
            return Some(said);
        }
        let yours = self
            .wording
            .is_some_and(|wording| wording.names_your_hand());
        (yours && objects == Objects::TriggeredOnIn(Zone::Graveyard))
            .then(|| self.acts(("return", "returns"), objects, " to your hand"))
    }

    /// "Double all damage that creatures you control with counters on them would deal"
    /// ([`crate::Wording::says_double_all`]), of damage a source deals to anything.
    pub(super) fn doubles_all_damage(&mut self, matching: DamageMatch, n: u8) -> Option<String> {
        let marked = (self.wording).is_some_and(|wording| wording.names_double_all());
        if !marked || n != 2 || matching.to.is_some() || matching.combat.is_some() {
            return None;
        }
        if matching.source == Filter::OneOf(&Objects::This) {
            let subject = self.objects(Objects::This);
            return Some(format!("double all damage {subject} would deal"));
        }
        let kind = if names_a_card_type(matching.source) {
            super::filters::Kind::Permanent
        } else {
            super::filters::Kind::Source
        };
        let sources = self.noun(matching.source, kind).plural(kind);
        Some(format!("double all damage that {sources} would deal"))
    }
}

fn names_a_card_type(filter: Filter) -> bool {
    match filter {
        Filter::Types(_) => true,
        Filter::All(parts) => parts.iter().any(|&part| names_a_card_type(part)),
        _ => false,
    }
}

/// The kind of counter `filter` asks a permanent to lack.
fn lacked_counter(filter: Filter) -> Option<CounterKind> {
    match filter {
        Filter::Not(&Filter::WithCounter(kind)) => kind,
        Filter::All(parts) => parts.iter().find_map(|&part| lacked_counter(part)),
        _ => None,
    }
}
