//! The words of a player's search of their own library: what they look for, where the cards found
//! go and when the library is shuffled ([`Found`]).

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::{counted, list, number, with_article};
use super::{exiles, search};
use crate::effect::{Amount, Found, Players};
use crate::filter::Filter;

impl Ctx {
    /// "An instant card or a card with flash": one card of a type or of a keyword is two
    /// phrases, each with its article.
    fn card_or_card_with(&mut self, filter: Filter, count: Amount) -> Option<String> {
        let Filter::AnyOf(kinds) = filter else {
            return None;
        };
        if count == Amount::Fixed(1)
            && let Some(names) = search::either_name(filter)
        {
            return Some(format!("a card named {}", list(&names, "or")));
        }
        let keyword = |kind: &Filter| matches!(kind, Filter::Keywords(_));
        // "A basic land card or a Gate card" takes both articles too.
        let basic_land_or = matches!(
            kinds,
            [Filter::All(parts), Filter::SubtypeWord(_)]
                if parts.contains(&Filter::Supertypes(crate::Supertypes::BASIC))
        );
        let keyworded = kinds.iter().any(keyword) && !kinds.iter().all(keyword);
        if count != Amount::Fixed(1) || !(keyworded || basic_land_or) {
            return None;
        }
        let each: Vec<String> = (kinds.iter())
            .map(|&kind| {
                with_article(&self.noun(kind, Kind::Card(None)).singular(Kind::Card(None)))
            })
            .collect();
        Some(list(&each, "or"))
    }

    /// "Search your library for a basic land card, reveal it, put it into your hand, then
    /// shuffle" ([CR 701.23](https://yawgatog.com/resources/magic-rules/#R70123)).
    #[allow(
        clippy::too_many_lines,
        reason = "one arm for each place a found card goes"
    )]
    pub(in crate::render) fn search(
        &mut self,
        player: Players,
        filter: Filter,
        count: Amount,
        found: Found,
    ) -> Vec<String> {
        let several = !matches!(count, Amount::Fixed(1));
        // "Up to X Forest cards, where X is the number of permanents destroyed this way, put
        // those cards onto the battlefield": X is explained before what becomes of them.
        let destroyed = self.where_x && count == Amount::DestroyedThisWay;
        let optional = self.may;
        self.exiled_one = !several && exiles(found);
        // A player searches their own library, so what you find is yours.
        self.those_yours = player == Players::You;
        let apart = matches!(found, Found::Split { .. })
            && player == Players::You
            && (self.wording).is_some_and(|wording| wording.shuffles_apart());
        let mut clauses = vec![self.clause(player, ("search", "searches"), |c| {
            if let Filter::AnyOf(kinds) = filter
                && let Some(words) = c.one_of_each(player, kinds, found)
            {
                return words;
            }
            let noun = c.noun(filter, Kind::Card(None));
            let (one, many) = (
                noun.singular(Kind::Card(None)),
                // Several cards of either of two types are "artifact and/or creature cards".
                noun.some_of_each(Kind::Card(None)),
            );
            // A search for cards with a quality may find fewer than it names (see CR 701.23b),
            // which Oracle says as "up to" for more than one. The largest count already reads
            // "any number of", which needs no "up to" (see `counted`).
            // "That many" of them is "up to that many" likewise.
            let cards = if destroyed {
                format!("up to X {many}, where X is the number of permanents destroyed this way")
            } else if let Amount::PlayersWithMore(..) | Amount::PlayersWithAtLeastMore(..) = count {
                // "Up to X Plains cards, where X is the number of players who control more lands
                // than you."
                format!("up to X {many}, where X is {}", c.amount(count))
            } else if let Amount::Difference(..) = count {
                // "A number of Plains cards equal to the difference".
                format!("a number of {}", c.count_of(count, &one, &many))
            } else if let Some(each) = c.card_or_card_with(filter, count) {
                each
            } else if matches!(count, Amount::Carried | Amount::ThatMany)
                // A search for cards of any kind says no "up to": "search your library for
                // three cards".
                || matches!(count, Amount::Fixed(n) if n > 1 && n != u8::MAX)
                    && (filter != Filter::Any
                        || matches!(found, Found::DifferentNamesTargetSplitRestToHand { .. }))
                || matches!(count, Amount::X) && filter == Filter::Any
            {
                format!("up to {}", c.count_of(count, &one, &many))
            } else {
                c.count_of(count, &one, &many)
            };
            let library = c.possessive(player);
            let it = if several { "them" } else { "it" };
            let that = if several { "those cards" } else { "that card" };
            let verb = |base, third| if optional { base } else { c.verb(base, third) };
            let shuffle = verb("shuffle", "shuffles");
            let put = verb("put", "puts");
            let found = match found {
                Found::OntoBattlefieldTappedWithoutShuffle => {
                    return format!("{library} library for {cards} and {put} {it} onto the battlefield tapped");
                }
                Found::OntoBattlefieldWithoutShuffle => {
                    return format!("{library} library for {cards} and {put} {it} onto the battlefield");
                }
                Found::KeepWithoutShuffle => {
                    return format!("{library} library for {cards}");
                }
                Found::DifferentNamesOpponentSplit { to_graveyard: n }
                | Found::DifferentNamesOpponentSplitRestToHand { to_graveyard: n }
                | Found::DifferentNamesTargetSplitRestToHand { to_graveyard: n } => {
                    let found = search::opponent_split(found, n, &cards, &library, shuffle);
                    return format!("{library} library for {found}");
                }
                Found::DifferentNamesExileOpponentShuffles { to_library } => {
                    let n = number(to_library);
                    let chosen = if to_library == 1 { "that card" } else { "those cards" };
                    return format!("{library} library for {cards} with different names and exile them. An opponent chooses {n} of those cards. {} {chosen} into {library} library", verb("shuffle", "shuffles"));
                }
                Found::DifferentNamesOpponentSplitToHand => {
                    return format!("{library} library for exactly two {many} that have different names. If you do, reveal those cards. An opponent chooses one of them. Put the chosen card into {library} hand and the other into {library} graveyard, then {shuffle}");
                }
                Found::DifferentNamesOpponentShuffle { to_library } => {
                    let found = search::opponent_shuffle(&cards, &library, to_library);
                    return format!("{library} library for {found}");
                }
                Found::DifferentQualityOpponentShuffles { quality, shuffle: chosen } => {
                    let quality = quality.singular();
                    let n = number(chosen);
                    return format!("{library} library for {cards} with different {quality}s and reveal them. An opponent chooses {n} of those cards. {} the chosen cards into {library} library and put the rest into {library} hand", verb("shuffle", "shuffles"));
                }
                Found::OnTopAfterShuffle => {
                    let order = search::in_any_order(several);
                    return format!(
                        "{library} library for {cards}, then {shuffle} and {put} {that} on top{order}"
                    );
                }
                Found::RevealOnTopAfterShuffle => {
                    let reveal = verb("reveal", "reveals");
                    let order = search::in_any_order(several);
                    return format!(
                        "{library} library for {cards}, {reveal} {it}, then {shuffle} and {put} {that} on top{order}"
                    );
                }
                Found::IntoGraveyard => format!("{put} {that} into {library} graveyard"),
                Found::ToHand => format!("{put} {that} into {library} hand"),
                Found::ItToHand => format!("{put} {it} into {library} hand"),
                Found::RevealToHand | Found::RevealOneOfEachToHand => format!(
                    "{} {it}, {} {it} into {library} hand",
                    verb("reveal", "reveals"),
                    put
                ),
                Found::RevealToHandOrGraveyard => {
                    let reveal = verb("reveal", "reveals");
                    format!("{reveal} {it}, {put} {it} into {library} hand or graveyard")
                }
                Found::OntoBattlefield => {
                    format!("{put} {it} onto the battlefield")
                }
                Found::ThatCardOntoBattlefield => {
                    format!("{put} {that} onto the battlefield")
                }
                Found::OntoBattlefieldTapped | Found::OntoBattlefieldTappedOneUnderYou => {
                    let them = if destroyed { that } else { it };
                    format!("{put} {them} onto the battlefield tapped")
                }
                Found::OntoBattlefieldAttachedToThis
                | Found::OntoBattlefieldAttachedToTarget
                | Found::OntoBattlefieldAttachedToPlayer(_) => {
                    c.attached(found, put, (that, it))
                }
                Found::DifferentNamesExileWithThis => {
                    let exile = verb("exile", "exiles");
                    return format!("{library} library for {cards} that have different names, {exile} {it}, then {shuffle}");
                }
                Found::RandomDistinctToHand { required } => {
                    let reveal = verb("reveal", "reveals");
                    let shuffle = verb("Shuffle", "Shuffles");
                    let cards = c.count_of(count, &one, &many);
                    let n = number(required);
                    return format!("{library} library for {cards} and {reveal} {it}. If you {reveal} {n} cards with different names, choose one of them at random and {put} that card into {library} hand. {shuffle} the rest into {library} library");
                }
                Found::DifferentNamesRevealToHand => {
                    let reveal = verb("reveal", "reveals");
                    let cards = format!("up to {}", c.count_of(count, &one, &many));
                    // "With different names that each have mana value X".
                    let cards = match cards.split_once(" with mana value ") {
                        Some((head, value)) => {
                            format!("{head} with different names that each have mana value {value}")
                        }
                        None => format!("{cards} that each have different names"),
                    };
                    return format!("{library} library for {cards}, {reveal} {it}, {put} {it} into {library} hand, then {shuffle}");
                }
                Found::TappedSharingLandType => {
                    let cards = format!("up to {}", c.count_of(count, &one, &many));
                    return format!("{library} library for {cards} that share a land type, {put} {it} onto the battlefield tapped, then {shuffle}");
                }
                Found::DifferentNamesOntoBattlefieldTapped => {
                    // "Up to two basic land cards and/or Town cards with different names".
                    let cards = format!("up to {}", c.count_of(count, &one, &many));
                    return format!("{library} library for {cards} with different names, {put} {it} onto the battlefield tapped, then {shuffle}");
                }
                Found::OntoBattlefieldUpToTotal { stat, total } => {
                    let stat = stat.name();
                    return format!("{library} library for any number of {many} with total {stat} {total} or less, {put} them onto the battlefield, then {shuffle}");
                }
                Found::DifferentNamesOntoBattlefield => {
                    let cards = format!("up to {}", c.count_of(count, &one, &many));
                    return format!("{library} library for {cards} with different names, {put} {it} onto the battlefield, then {shuffle}");
                }
                Found::Split { .. } | Found::SplitMany { .. } => {
                    c.found_split(player, found, put, count)
                }
                Found::Exile | Found::ExileAll | Found::ExileWithThis => {
                    format!("{} {it}", verb("exile", "exiles"))
                }
                Found::ExileFaceDown => format!("{} {it} face down", verb("exile", "exiles")),
                Found::TappedWithCounters { kind, count } => {
                    let name = kind.name();
                    let counters = counted(count, &format!("{name} counter"), &format!("{name} counters"));
                    format!("{put} {it} onto the battlefield tapped with {counters} on {it}")
                }
                Found::OntoBattlefieldWithCounters { kind, count } => {
                    let name = kind.name();
                    let one = format!("additional {name} counter");
                    let counters = counted(count, &one, &format!("additional {name} counters"));
                    format!("{put} that card onto the battlefield with {counters} on {it}")
                }
                Found::OntoBattlefieldWithCounted { kind, count } => {
                    c.found_with_counted((put, it), kind, *count)
                }
                Found::Sorted {
                    mana_value_at_most,
                    then,
                    otherwise,
                } => {
                    let reveal = verb("reveal", "reveals");
                    let after = if optional {
                        format!("If you search your library this way, {shuffle}")
                    } else {
                        format!("Then {shuffle}")
                    };
                    let sorted = c.sorted(player, (put, it), mana_value_at_most, (then, otherwise));
                    return format!("{library} library for {cards} and {reveal} {it}. {sorted}. {after}");
                }
                Found::OneOfEach(_) => unreachable!("worded above"),
                Found::ExileCounting { .. } => unreachable!("a search of several zones only"),
                Found::MayEnterElseHand(types) => {
                    let placed = c.may_enter_else_hand(player, put, types);
                    return format!("{library} library for {cards}. {placed}. Then {shuffle}");
                }
                Found::MayEnterTappedIfElseHand(condition) => {
                    let reveal = verb("reveal", "reveals");
                    let placed = c.may_enter_tapped_if_else_hand(player, put, condition);
                    return format!(
                        "{library} library for {cards} and {reveal} {it}. {placed}. Then {shuffle}"
                    );
                }
                Found::MayEnterInsteadOfHandIf(condition) => {
                    let reveal = verb("reveal", "reveals");
                    let placed = c.may_enter_instead_of_hand(player, (put, it), shuffle, condition);
                    return format!("{library} library for {cards}, {reveal} {it}, {placed}");
                }
                Found::EntersInsteadOfHandIf { condition, filter } => {
                    let reveal = verb("reveal", "reveals");
                    let placed =
                        c.enters_instead_of_hand(player, (put, it), shuffle, (condition, filter));
                    return format!("{library} library for {cards}, {reveal} {it}, {placed}");
                }
                Found::ByType(places) => {
                    let reveal = verb("reveal", "reveals");
                    let sorted = c.by_type(player, (put, it), &places);
                    return format!("{library} library for {cards} and {reveal} {it}. {sorted}. Then {shuffle}");
                }
            };
            if apart {
                return format!("{library} library for {cards}, {found}");
            }
            format!("{library} library for {cards}, {found}, then {shuffle}")
        })];
        if apart {
            clauses.push("shuffle".to_owned());
        }
        clauses
    }
}
