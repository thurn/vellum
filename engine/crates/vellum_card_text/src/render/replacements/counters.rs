//! The words of a replacement of how many counters are put on permanents and players, and of the
//! counters a permanent enters with.

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::{number, with_article};
use super::Count;
use crate::continuous::DamageMatch;
use crate::counter::CounterKind;
use crate::definition::{Reference, ReferenceNoun};
use crate::effect::{Amount, Objects, PaidAmount, Players, Recipients};
use crate::filter::Filter;
use crate::ids::Zone;

impl Ctx {
    /// "This creature enters with two +1/+1 counters on it", in the words of each amount.
    #[allow(clippy::too_many_lines, reason = "one case per way to say the count")]
    pub(super) fn enters_with_counters(
        &mut self,
        this: &str,
        kind: CounterKind,
        n: Amount,
    ) -> String {
        let singular = format!("{} counter", kind.name());
        // Custodi Soulbinders' "X +1/+1 counters on it, where X is the number of other creatures
        // on the battlefield".
        if self.where_x && matches!(n, Amount::Count(_)) {
            let count = self.amount(n);
            return format!("{this} enters with X {singular}s on it, where X is {count}");
        }
        if n == Amount::OTHER_SPELLS_CAST_BY_ANYONE {
            return format!(
                "{this} enters with {} on it for each other spell cast this turn",
                with_article(&singular)
            );
        }
        if let Some((times, group)) = super::super::words::spent_groups(n) {
            let counters = super::super::words::counted(times, &singular, &format!("{singular}s"));
            return format!(
                "{this} enters with {counters} on it for each {group} spent to cast it"
            );
        }
        // "Two +1/+1 counters on it for each creature that convoked it".
        if let Amount::Times(times, &Amount::Count(&Objects::Convoked)) = n {
            let counters = self.count_of(Amount::Fixed(times), &singular, &format!("{singular}s"));
            return format!(
                "{this} enters with {counters} on it for each creature that convoked it"
            );
        }
        // The Swarmlord's "two +1/+1 counters on it for each time you've cast your commander".
        if let Amount::Times(times, &Amount::CommanderCasts(players)) = n {
            let counters = super::super::words::counted(times, &singular, &format!("{singular}s"));
            let cast = self.has_cast_commander(players);
            return format!("{this} enters with {counters} on it for each time {cast}");
        }
        // Gluttonous Hellkite's "two +1/+1 counters on it for each creature sacrificed this way".
        if let Amount::Times(times, &Amount::Paid(PaidAmount::SacrificedForSpell)) = n {
            let counters = super::super::words::counted(times, &singular, &format!("{singular}s"));
            return format!(
                "{this} enters with {counters} on it for each creature sacrificed this way"
            );
        }
        // Naya Soulbeast's "X +1/+1 counters on it, where X is the total mana value of all cards
        // revealed this way".
        if let Amount::NotedOnSpell(noted) = n {
            let noted = self.amount(*noted);
            return format!("{this} enters with X {singular}s on it, where X is {noted}");
        }
        // Glinting Creeper's "two +1/+1 counters on it for each color of mana spent to cast it".
        if let Amount::Paid(PaidAmount::ColorsSpent)
        | Amount::Times(_, &Amount::Paid(PaidAmount::ColorsSpent)) = n
        {
            let times = if let Amount::Times(times, _) = n {
                times
            } else {
                1
            };
            let counters = super::super::words::counted(times, &singular, &format!("{singular}s"));
            return format!(
                "{this} enters with {counters} on it for each color of mana spent to cast it"
            );
        }
        // Hamlet Vanguard's "two +1/+1 counters on it for each other nontoken Human you control".
        if let Amount::Times(times, &Amount::Count(objects)) = n {
            let counters = super::super::words::counted(times, &singular, &format!("{singular}s"));
            let each = self.one_of_counted(*objects);
            return format!("{this} enters with {counters} on it for each {each}");
        }
        // "A number of +1/+1 counters on it equal to one plus the number of other creatures you
        // control".
        if let Amount::Plus(added, &Amount::Count(objects)) = n {
            let added = number(added);
            let count = self.amount(Amount::Count(objects));
            return format!(
                "{this} enters with a number of {singular}s on it equal to {added} plus {count}"
            );
        }
        // "A number of stun counters on it equal to three minus X".
        if let Amount::Difference(&Amount::Fixed(from), &Amount::X) = n {
            let from = number(from);
            return format!(
                "{this} enters with a number of {singular}s on it equal to {from} minus X"
            );
        }
        // Thought Sponge's "the greatest number of cards an opponent has drawn this turn".
        if let Amount::Most(
            Players::EachOpponent,
            &Amount::Tally(Players::You, crate::Tally::CardsDrawn, crate::Span::ThisTurn),
        ) = n
        {
            return format!(
                "{this} enters with a number of {singular}s on it equal to the greatest number \
                 of cards an opponent has drawn this turn"
            );
        }
        // Investigator's Journal's "the greatest number of creatures a player controls": each
        // player counts their own, so the count's "you" is that player.
        if let Amount::Most(
            Players::EachPlayer,
            &Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[Filter::Types(types), Filter::Whose(&Players::You)]),
            }),
        ) = n
        {
            let kind = Kind::Permanent;
            let several = self.noun(Filter::Types(types), kind).plural(kind);
            return format!(
                "{this} enters with a number of {singular}s on it equal to the greatest number \
                 of {several} a player controls"
            );
        }
        // Embodiment of Agonies' "a +1/+1 counter on it for each different mana cost among
        // nonland cards in your graveyard".
        if let Amount::Distinct(crate::Quality::ManaCost, objects) = n {
            let among = self.counted_objects(*objects);
            return format!(
                "{this} enters with {} on it for each different mana cost among {among}",
                with_article(&singular)
            );
        }
        // "A +1/+1 counter on it for each loyalty counter on planeswalkers you control".
        if let Amount::Counters(objects @ Objects::All { .. }, counted) = n {
            let on = self.counted_objects(objects);
            return format!(
                "{this} enters with {} on it for each {} counter on {on}",
                with_article(&singular),
                counted.name()
            );
        }
        // Realm Seekers' "X +1/+1 counters on it, where X is the total number of cards in all
        // players' hands".
        if let Amount::Count(Objects::InZoneOf {
            zone: Zone::Hand,
            players: Players::EachPlayer,
            filter: Filter::Any,
        }) = n
        {
            return format!(
                "{this} enters with X {singular}s on it, where X is {}",
                self.amount(n)
            );
        }
        // Undergrowth Scavenger's "equal to the number of creature cards in all graveyards".
        if let Amount::Count(Objects::InZoneOf {
            zone: Zone::Graveyard,
            players: Players::EachPlayer,
            ..
        }) = n
        {
            return format!(
                "{this} enters with a number of {singular}s on it equal to {}",
                self.amount(n)
            );
        }
        if matches!(
            n,
            Amount::RemovedFromDraft(_) | Amount::HighestNotedInDraft(_)
        ) {
            return format!(
                "{this} enters with X {singular}s on it, where X is {}",
                self.amount(n)
            );
        }
        if let Amount::Count(objects) = n {
            let each = self.one_of_counted(*objects);
            return format!(
                "{this} enters with {} on it for each {each}",
                with_article(&singular)
            );
        }
        // Ulasht, the Hate Seed's "a +1/+1 counter on it for each other red creature you control and
        // a +1/+1 counter on it for each other green creature you control": two counts of the
        // battlefield, where one creature may be in both.
        if let Amount::Sum(
            &Amount::Count(
                first @ Objects::Other(Objects::All {
                    zone: Zone::Battlefield,
                    ..
                }),
            ),
            &Amount::Count(
                second @ Objects::Other(Objects::All {
                    zone: Zone::Battlefield,
                    ..
                }),
            ),
        ) = n
        {
            let first = self.one_of_counted(*first);
            let second = self.one_of_counted(*second);
            let counter = with_article(&singular);
            return format!(
                "{this} enters with {counter} on it for each {first} and {counter} on it for \
                 each {second}"
            );
        }
        // Unbreathing Horde's "for each other Zombie you control and each Zombie card in your
        // graveyard".
        if let Amount::Sum(&Amount::Count(first), &Amount::Count(second)) = n {
            let first = self.one_of_counted(*first);
            let second = self.one_of_counted(*second);
            return format!(
                "{this} enters with {} on it for each {first} and each {second}",
                with_article(&singular)
            );
        }
        if let Amount::Tally(players, crate::Tally::LandsEntered, _) = n {
            let lands = self.lands_entered(players);
            return format!(
                "{this} enters with {} on it for each {lands}",
                with_article(&singular)
            );
        }
        // Beside the counters a planeswalker enters with for its loyalty.
        if let Amount::Tally(Players::You, crate::Tally::InstantsAndSorceriesCast, _) = n {
            return format!(
                "{this} enters with an additional {singular} on it for each instant and sorcery \
                 spell you've cast this turn"
            );
        }
        // Grizzly Ghoul's "for each creature that died this turn", whoever controlled it.
        if let Amount::Tally(Players::EachPlayer, crate::Tally::CreaturesDied, _) = n {
            return format!(
                "{this} enters with {} on it for each creature that died this turn",
                with_article(&singular)
            );
        }
        // The check keeps the other tallies of deaths to "you" and "this turn".
        if let Amount::Tally(_, crate::Tally::CreaturesDied, _) = n {
            return format!(
                "{this} enters with {} on it for each creature that died under your control this \
                 turn",
                with_article(&singular)
            );
        }
        if let Amount::Paid(PaidAmount::ManaSpent(Objects::This)) = n {
            return format!(
                "{this} enters with a number of {singular}s on it equal to the amount of mana \
                 spent to cast it"
            );
        }
        // Ulamog, the Defiler's "equal to the greatest mana value among cards in exile".
        if let Amount::Greatest(
            _,
            Objects::All {
                zone: Zone::Exile, ..
            },
        ) = n
        {
            return format!(
                "{this} enters with a number of {singular}s on it equal to {}",
                self.amount(n)
            );
        }
        if let Amount::Paid(PaidAmount::TimesKicked) = n {
            return format!(
                "{this} enters with {} on it for each time it was kicked",
                with_article(&singular)
            );
        }
        if let Amount::Times(each, &Amount::Paid(PaidAmount::TimesKicked)) = n {
            let number = super::super::words::number(each);
            return format!(
                "{this} enters with {number} {singular}s on it for each time it was kicked"
            );
        }
        // Inferno Project's "where X is the total mana value of instant and sorcery cards in your
        // graveyard".
        if let Amount::ManaValue(Objects::InZoneOf {
            zone: Zone::Graveyard,
            ..
        }) = n
        {
            return format!(
                "{this} enters with X {singular}s on it, where X is {}",
                self.amount(n)
            );
        }
        // Dralnu's Pet's "where X is the discarded card's mana value".
        if let Amount::ManaValue(Objects::Paid(crate::CostAction::Discard)) = n {
            let value = self.amount(n);
            return format!("{this} enters with X {singular}s on it, where X is {value}");
        }
        if let Amount::ManaValue(Objects::Paid(action)) = n {
            let paid = self.paid_noun(action);
            return format!(
                "{this} enters with X {singular}s on it, where X is the mana value of {paid}"
            );
        }
        // "X +1/+1 counters on it, where X is the amount of life you've gained this turn".
        if let Amount::Tally(crate::Players::You, crate::Tally::LifeGained, crate::Span::ThisTurn) =
            n
        {
            return format!(
                "{this} enters with X {singular}s on it, where X is the amount of life you've \
                 gained this turn"
            );
        }
        // Cryptborn Horror's "X +1/+1 counters on it, where X is the total life lost by your
        // opponents this turn".
        if let Amount::Tally(
            crate::Players::EachOpponent,
            crate::Tally::LifeLost,
            crate::Span::ThisTurn,
        ) = n
        {
            return format!(
                "{this} enters with X {singular}s on it, where X is the total life lost by your \
                 opponents this turn"
            );
        }
        if let Amount::Greatest(..) | Amount::Life(_) = n {
            return format!(
                "{this} enters with X {singular}s on it, where X is {}",
                self.amount(n)
            );
        }
        let counters = self.count_of(n, &singular, &format!("{singular}s"));
        format!("{this} enters with {counters} on it")
    }

    /// "If an effect would put one or more counters on a permanent you control, it puts twice
    /// that many of those counters on that permanent instead", or without `only_effects`, "If
    /// one or more +1/+1 counters would be put on a creature you control, that many plus one
    /// +1/+1 counters are put on it instead".
    pub(super) fn replaced_counters(
        &mut self,
        objects: &Filter,
        kind: Option<CounterKind>,
        only_effects: bool,
        [by, players]: [Option<Players>; 2],
        count: Count,
    ) -> String {
        let noun = self.noun(*objects, Kind::Permanent);
        let on = noun.indefinite(Kind::Permanent);
        let counters = match kind {
            Some(kind) => format!("{} counters", kind.name()),
            None => "counters".to_owned(),
        };
        let many = match count {
            Count::Multiply(2) => "twice that many".to_owned(),
            Count::Multiply(n) => format!("{} times that many", number(n)),
            Count::Plus(n) => format!("that many plus {}", number(n)),
            Count::Half => "half that many".to_owned(),
            Count::Minus(n) => format!("that many minus {}", number(n)),
        };
        if let (None, Some(who), Filter::Not(Filter::Any)) = (by, players, objects) {
            return self.counters_got(who, kind, &many);
        }
        if let Some(by) = by {
            let clause =
                self.counters_put_by(by, objects, players, kind.is_none(), &counters, &many);
            return match count {
                Count::Half => format!("{clause}, rounded down"),
                Count::Multiply(_) | Count::Plus(_) | Count::Minus(_) => clause,
            };
        }
        // The number comes after the counters: "that many -1/-1 counters minus one are put".
        if let (Count::Minus(n), Some(_), false) = (count, kind, only_effects) {
            return format!(
                "if one or more {counters} would be put on {on}, that many {counters} minus {} are \
                 put on it instead",
                number(n)
            );
        }
        if only_effects {
            let that = noun.that_permanent();
            format!(
                "if an effect would put one or more {counters} on {on}, it puts {many} of those \
                 counters on {that} instead"
            )
        } else {
            let rest = match kind {
                Some(_) => counters.clone(),
                None => "of each of those kinds of counters".to_owned(),
            };
            // "Are put on that permanent", where the card's wording says so.
            let there = if kind.is_none() && self.says_that_permanent() {
                noun.that_permanent()
            } else {
                "it".to_owned()
            };
            format!(
                "if one or more {counters} would be put on {on}, {many} {rest} are put on {there} \
                 instead"
            )
        }
    }
    /// Whether the card calls the object of this ability "that permanent".
    fn says_that_permanent(&self) -> bool {
        self.wording.is_some_and(|wording| {
            (wording.references().iter())
                .any(|&(_, word)| word == Reference::That(ReferenceNoun::Permanent))
        })
    }

    /// "If you would get one or more {E}, you get that many plus one {E} instead": counters a
    /// player gets, whoever gives them.
    fn counters_got(&mut self, who: Players, kind: Option<CounterKind>, many: &str) -> String {
        let player = self.player(who);
        let they = if who == Players::You { "you" } else { "they" };
        let counters = match kind {
            Some(CounterKind::Energy) => "{E}".to_owned(),
            Some(kind) => format!("{} counters", kind.name()),
            None => "counters".to_owned(),
        };
        // "That many plus one of each of those kinds of counters".
        let got = match kind {
            Some(_) => counters.clone(),
            None => "of each of those kinds of counters".to_owned(),
        };
        format!("if {player} would get one or more {counters}, {they} get {many} {got} instead")
    }

    /// "If a source you control would deal noncombat damage to a creature an opponent controls, put
    /// that many -1/-1 counters on that creature instead" ([`crate::Rewrite::AsCounters`]).
    pub(super) fn damage_as_counters(
        &mut self,
        matching: DamageMatch,
        kind: CounterKind,
    ) -> String {
        let source = self
            .noun(matching.source, Kind::Source)
            .indefinite(Kind::Source)
            .replace(" creature source", " creature");
        let damage = super::super::prevention::damage_kind(matching.combat);
        let that = if let Some(Recipients::Permanents(Objects::All { filter, .. })) = matching.to {
            self.noun(filter, Kind::Permanent).that_permanent()
        } else {
            "that permanent".to_owned()
        };
        let to = matching
            .to
            .map_or_else(|| "a permanent".to_owned(), |to| self.one_recipient(to));
        // With no source named, the event is the damage itself, and a permanent that replaces
        // damage to itself is "it" after that.
        let (event, that) = if matching.source == Filter::Any {
            let itself = matching.to == Some(Recipients::Permanents(Objects::This));
            let that = if itself { "it".to_owned() } else { that };
            (format!("{damage} would be dealt to {to}"), that)
        } else {
            (format!("{source} would deal {damage} to {to}"), that)
        };
        format!(
            "if {event}, put that many {} counters on {that} instead",
            kind.name()
        )
    }

    /// "If damage would be dealt to you, put that many depletion counters on this enchantment
    /// instead" ([`crate::Rewrite::AsCountersOnThis`]).
    pub(super) fn damage_as_counters_on_this(
        &mut self,
        matching: DamageMatch,
        kind: CounterKind,
    ) -> String {
        let damage = super::super::prevention::damage_kind(matching.combat);
        let to = matching.to.map_or_else(
            || "a permanent or player".to_owned(),
            |to| self.one_recipient(to),
        );
        let event = if matching.source == Filter::Any {
            format!("{damage} would be dealt to {to}")
        } else {
            let source = self
                .noun(matching.source, Kind::Source)
                .indefinite(Kind::Source);
            format!("{source} would deal {damage} to {to}")
        };
        let this = self.this_word();
        format!(
            "if {event}, put that many {} counters on {this} instead",
            kind.name()
        )
    }

    /// "If a creature would deal combat damage to this creature, prevent that damage and put a
    /// +1/+1 counter on this creature" ([`crate::Rewrite::PreventAndPutCounter`]).
    pub(super) fn prevented_matching_for_a_counter(
        &mut self,
        matching: DamageMatch,
        kind: CounterKind,
    ) -> String {
        // "A creature", not "a creature source".
        let source = self
            .noun(matching.source, Kind::Source)
            .indefinite(Kind::Source)
            .replace(" creature source", " creature");
        let damage = super::super::prevention::damage_kind(matching.combat);
        let to = matching.to.map_or_else(
            || "a permanent or player".to_owned(),
            |to| self.one_recipient(to),
        );
        let this = self.this_word();
        let counter = with_article(kind.name());
        if matching.source == Filter::Any {
            return format!(
                "if {damage} would be dealt to {to}, prevent that damage and put {counter} \
                 counter on {this}"
            );
        }
        format!(
            "if {source} would deal {damage} to {to}, prevent that damage and put {counter} \
             counter on {this}"
        )
    }
}
