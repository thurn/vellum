//! The rules text of how a created token arrives ([`crate::Arrival`]): "a tapped Treasure
//! token", "... that are tapped and attacking", "a token that's a copy of ... and that's
//! tapped and attacking".

use super::Ctx;
use super::words::counted;
use crate::counter::CounterKind;
use crate::definition::CardDef;
use crate::effect::{Amount, Arrival, Attacking, Defenders, Players};

/// The objects an optional creation prompt names, such as "a Treasure token".
pub fn render_created_tokens(
    token: &'static CardDef,
    count: Amount,
    arrival: Arrival,
    words: &crate::Words,
) -> String {
    let mut ctx = Ctx {
        words: *words,
        ..Ctx::bare(crate::AbilityKind::Spell)
    };
    ctx.created_tokens(token, count, arrival)
}

/// The counters an optional question offers to put on a permanent: "a +1/+1 counter", "two
/// charge counters".
pub fn render_counters(kind: CounterKind, count: u8) -> String {
    let kind = kind.name();
    counted(
        count,
        &format!("{kind} counter"),
        &format!("{kind} counters"),
    )
}

/// "Two +1/+1 counters", "X +1/+1 counters", or "one fewer revival counter" than the number an
/// ability carried (Nine-Lives Familiar).
fn counters_of(kind: CounterKind, count: Amount) -> String {
    if let Amount::Fixed(n) = count {
        render_counters(kind, n)
    } else if count == Amount::X {
        format!("X {} counters", kind.name())
    } else if count == Amount::Difference(&Amount::Carried, &Amount::Fixed(1)) {
        format!("one fewer {} counter", kind.name())
    } else {
        format!("[{count:?}] {} counters", kind.name())
    }
}

/// The counters of [`crate::PutOnto::counters`]: "a +1/+1 counter", "a hexproof counter and an
/// indestructible counter", "a flying counter, a first strike counter, and a lifelink counter".
pub(super) fn arrival_counters(counters: &[(CounterKind, Amount)]) -> String {
    let each: Vec<_> = (counters.iter())
        .map(|&(kind, n)| counters_of(kind, n))
        .collect();
    match each.as_slice() {
        [] => String::new(),
        [one] => one.clone(),
        [one, other] => format!("{one} and {other}"),
        [rest @ .., last] => format!("{}, and {last}", rest.join(", ")),
    }
}

/// A delayed copy can enter with counters based on the number the trigger remembered.
pub(super) fn token_enters_with(counters: &[(CounterKind, Amount)]) -> String {
    if let [
        (
            kind,
            Amount::Half {
                of: Amount::Carried,
                round_up,
            },
        ),
    ] = counters
    {
        let direction = if *round_up { "up" } else { "down" };
        return format!(
            "the token enters with half that many {} counters on it, rounded {direction}",
            kind.name()
        );
    }
    format!("the token enters with {} on it", arrival_counters(counters))
}

impl Ctx {
    /// "Create a tapped Treasure token", "create a 1/1 white Soldier creature token that's
    /// tapped and attacking that player or a planeswalker they control".
    pub(super) fn create_tokens(
        &mut self,
        player: Players,
        token: &'static CardDef,
        count: Amount,
        arrival: Arrival,
    ) -> String {
        if let Some(clause) = self
            .tokens_for_milled(player, token, count, arrival)
            .or_else(|| self.tokens_for_each_who(player, token, count, arrival))
        {
            return clause;
        }
        let clause = self.clause(player, ("create", "creates"), |c| {
            c.created_tokens(token, count, arrival)
        });
        // "Create three 1/1 red Warrior creature tokens. They gain menace."
        self.plural = count != Amount::Fixed(1);
        clause
    }

    pub(super) fn created_tokens(
        &mut self,
        token: &'static CardDef,
        count: Amount,
        arrival: Arrival,
    ) -> String {
        // "Tapped" alone is an adjective before the token: "a tapped Treasure token".
        let adjective = if arrival.tapped && arrival.attacking.is_none() {
            "tapped "
        } else {
            ""
        };
        // The spell may have an X of its own, so this amount is not called X.
        if matches!(count, Amount::ExcessDamage(_)) {
            let two = self.tokens_with_adjectives(token, Amount::Fixed(2), adjective);
            let tokens = two.strip_prefix("two ").unwrap_or(&two);
            return format!(
                "a number of {tokens} equal to the amount of excess damage dealt to that \
                 creature this way"
            );
        }
        let tokens = self.tokens_with_adjectives(token, count, adjective);
        match self.arrival_words(arrival, count) {
            Some(words) => format!("{tokens} {words}"),
            None => tokens,
        }
    }

    /// The words after the tokens that say how they arrive, beyond a "tapped" before them:
    /// "that's tapped and attacking", "that are tapped and attacking that player or a
    /// planeswalker they control", "with two +1/+1 counters on it". `None` when nothing
    /// follows.
    pub(super) fn arrival_words(&mut self, arrival: Arrival, count: Amount) -> Option<String> {
        let one = matches!(count, Amount::Fixed(1));
        let mut words = Vec::new();
        if let Some(attacking) = arrival.attacking {
            let that = if one { "that's" } else { "that are" };
            words.push(match attacking {
                // Oracle leaves the defender unsaid when any opponent may be attacked ("tapped
                // and attacking", as Hero of Bladehold's tokens): its controller chooses.
                Attacking::Players(Defenders::EachOpponent) | Attacking::WhatCostAttacked => {
                    format!("{that} tapped and attacking")
                }
                Attacking::ThatPlayer => format!("{that} tapped and attacking that opponent"),
                Attacking::Players(whom) => {
                    let whom = self.player(*whom.players());
                    format!("{that} tapped and attacking {whom} or a planeswalker they control")
                }
            });
        }
        if !arrival.counters.is_empty() {
            let counters = arrival_counters(arrival.counters);
            let on = if one { "it" } else { "them" };
            words.push(format!("with {counters} on {on}"));
        }
        (!words.is_empty()).then(|| words.join(" "))
    }
}
