//! The rules text of how a created token arrives ([`crate::Arrival`]): "a tapped Treasure
//! token", "... that are tapped and attacking", "a token that's a copy of ... and that's
//! tapped and attacking".

use super::Ctx;
use super::filters::Kind;
use super::words::{counted, list};
use crate::characteristics::Supertypes;
use crate::counter::CounterKind;
use crate::definition::CardDef;
use crate::effect::{Amount, Arrival, Attacking, Defenders, Objects, Players, PutOnto};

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

impl Ctx {
    /// An ability can use the same X for counters on entry and a later instruction.
    /// Render both counts in the same context so the ability explains X once.
    pub(super) fn arrival_counters(&mut self, counters: &[(CounterKind, Amount)]) -> String {
        let each: Vec<_> = counters
            .iter()
            .map(|&(kind, count)| {
                let name = kind.name();
                if count == Amount::Difference(&Amount::Carried, &Amount::Fixed(1)) {
                    format!("one fewer {name} counter")
                } else {
                    let counter = format!("{name} counter");
                    self.count_of(count, &counter, &format!("{counter}s"))
                }
            })
            .collect();
        list(&each, "and")
    }

    /// A delayed copy can enter with counters based on the number the trigger remembered.
    pub(super) fn token_enters_with(&mut self, counters: &[(CounterKind, Amount)]) -> String {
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
        format!(
            "the token enters with {} on it",
            self.arrival_counters(counters)
        )
    }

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
            .or_else(|| self.tokens_for_each_controller(player, token, count, arrival))
        {
            return clause;
        }
        // "Whenever a player kicks a spell, you create": another player may have acted.
        self.state_you |= player == Players::You
            && self
                .trigger
                .is_some_and(super::triggers::is_each_players_kick);
        let clause = self.clause(player, ("create", "creates"), |c| {
            c.created_tokens(token, count, arrival)
        });
        // "Create three 1/1 red Warrior creature tokens. They gain menace."
        self.plural = count != Amount::Fixed(1);
        clause
    }

    /// "Create X 1/1 white Halfling creature tokens and X Food tokens."
    pub(super) fn create_tokens_of_each(
        &mut self,
        player: Players,
        tokens: &[&'static CardDef],
        count: Amount,
    ) -> String {
        let clause = self.clause(player, ("create", "creates"), |c| {
            let parts: Vec<_> = tokens.iter().map(|&token| c.tokens(token, count)).collect();
            list(&parts, "and")
        });
        self.plural = true;
        clause
    }

    /// "Create a Treasure token, a Clue token, and a Food token."
    pub(super) fn create_tokens_together(
        &mut self,
        player: Players,
        kinds: &[(&'static CardDef, u8)],
    ) -> String {
        let clause = self.clause(player, ("create", "creates"), |c| {
            let parts: Vec<_> = kinds
                .iter()
                .map(|&(token, count)| c.tokens(token, Amount::Fixed(count)))
                .collect();
            list(&parts, "and")
        });
        self.plural = !matches!(kinds, [(_, 1)]);
        clause
    }

    /// "For each creature attacking you, create a token that's a copy of that creature and
    /// that's blocking that creature" ([`crate::Bring::CopiesBlocking`]).
    pub(super) fn create_blocking_copies(&mut self, player: Players, attackers: Objects) -> String {
        let each = if let Objects::All { filter, .. } = attackers {
            // "For each creature ...", which the noun for one of them says after its article.
            let one = self
                .noun(filter, Kind::Permanent)
                .indefinite(Kind::Permanent);
            one.split_once(' ')
                .map_or(one.clone(), |(_, noun)| noun.to_owned())
        } else {
            self.objects(attackers)
        };
        let you = if player == Players::You {
            String::new()
        } else {
            format!("{} creates ", self.player(player))
        };
        let create = if you.is_empty() { "create " } else { &you };
        format!(
            "for each {each}, {create}a token that's a copy of that creature and that's blocking \
             that creature"
        )
    }

    /// "Create a 1/1 white Cat Soldier creature token with vigilance that's blocking that
    /// creature" ([`crate::Effect::CreateTokensBlocking`]).
    pub(super) fn create_blocking_tokens(&mut self, made: crate::BlockingTokens) -> String {
        let created = self.create_tokens(made.player, made.token, made.count, Arrival::NONE);
        let that = if made.count == Amount::Fixed(1) {
            "that's"
        } else {
            "that are"
        };
        format!("{created} {that} blocking {}", self.objects(made.blocking))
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
        if let Some(name) = entering_by_name(token, count, arrival) {
            return format!("{tokens}. {name} enters tapped and attacking");
        }
        // "Create a 2/2 green Wolf creature token that's tapped and attacking for each creature
        // card in your graveyard": how each one arrives comes before what is counted.
        if arrival.attacking.is_some()
            && arrival.counters.is_empty()
            && let Some((one, each)) = tokens.split_once(" for each ")
            && let Some(words) = self.arrival_words(arrival, Amount::Fixed(1))
        {
            return format!("{one} {words} for each {each}");
        }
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
            let tapped = if arrival.tapped { "tapped and " } else { "" };
            words.push(match attacking {
                // Oracle leaves the defender unsaid when any opponent may be attacked ("tapped
                // and attacking", as Hero of Bladehold's tokens): its controller chooses.
                Attacking::Players(Defenders::EachOpponent) | Attacking::WhatCostAttacked => {
                    format!("{that} {tapped}attacking")
                }
                Attacking::ThatPlayer => format!("{that} {tapped}attacking that opponent"),
                Attacking::Players(whom) => {
                    let whom = self.player(*whom.players());
                    format!("{that} {tapped}attacking {whom} or a planeswalker they control")
                }
            });
        }
        if !arrival.counters.is_empty() {
            let counters = self.arrival_counters(arrival.counters);
            let on = if one { "it" } else { "them" };
            words.push(format!("with {counters} on {on}"));
        }
        (!words.is_empty()).then(|| words.join(" "))
    }
}

/// The name of the one legendary token that enters tapped and attacking whoever its controller
/// chooses, which Oracle text names in a sentence of its own: "Ragavan enters tapped and
/// attacking."
fn entering_by_name(token: &CardDef, count: Amount, arrival: Arrival) -> Option<&'static str> {
    let face = token.front();
    (count == Amount::Fixed(1)
        && arrival.tapped
        && arrival.counters.is_empty()
        && arrival.attacking == Some(Attacking::Players(Defenders::EachOpponent))
        && face.supertypes.contains(Supertypes::LEGENDARY))
    .then_some(token.name)
}

/// The words after "onto the battlefield" that say how a card put there arrives, " tapped and
/// attacking". One put there under a player's control "enters tapped and attacking that player"
/// in a sentence of its own (Shark Shredder, Killer Clone).
pub(super) fn put_words(onto: &PutOnto) -> &'static str {
    match (onto.tapped, onto.attacking) {
        (true, Some(Attacking::ThatPlayer)) if onto.under.is_some() => {
            ". It enters tapped and attacking that player"
        }
        (true, Some(Attacking::ThatPlayer)) => " tapped and attacking that player",
        (true, Some(_)) => " tapped and attacking",
        (true, None) => " tapped",
        (false, Some(_)) => " attacking",
        (false, None) => "",
    }
}
