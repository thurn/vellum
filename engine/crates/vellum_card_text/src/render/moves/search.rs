//! The words of a library search that the place of what it finds needs more than a phrase
//! for: by mana value, by card type, or one card of each of several kinds.

use super::super::Ctx;
use super::super::filters::{Kind, zone_name};
use super::super::words::{list, with_article};
use super::super::zones::either_search;
use crate::Subtype;
use crate::continuous::ChosenKind;
use crate::effect::{Amount, ByType, Condition, Found, Objects, Players, PutTo};
use crate::filter::Filter;
use crate::ids::Zone;

/// One kind for each basic land type (see CR 305.6), as rules text orders them.
const BASIC_LAND_TYPES: &[Filter] = &[
    Filter::Subtype(Subtype::Plains),
    Filter::Subtype(Subtype::Island),
    Filter::Subtype(Subtype::Swamp),
    Filter::Subtype(Subtype::Mountain),
    Filter::Subtype(Subtype::Forest),
];

impl Ctx {
    /// "Put that card onto the battlefield attached to [this]"
    /// ([`Found::OntoBattlefieldAttachedToThis`]), or "put it onto the battlefield attached to
    /// that player" ([`Found::OntoBattlefieldAttachedToPlayer`]), whom the search's own words
    /// have named: "a Curse attached to enchanted player".
    pub(super) fn attached(&mut self, found: Found, put: &str, (that, it): (&str, &str)) -> String {
        let (card, host) = match found {
            Found::OntoBattlefieldAttachedToPlayer(Players::Enchanted) => {
                (it, "that player".to_owned())
            }
            Found::OntoBattlefieldAttachedToPlayer(to) => (it, self.player(to)),
            Found::OntoBattlefieldAttachedToTarget => (
                it,
                self.objects(vellum_card::Objects::Target(vellum_card::SpecIx::new(0))),
            ),
            _ => (that, self.objects(Objects::This)),
        };
        format!("{put} {card} onto the battlefield attached to {host}")
    }

    /// "Put it onto the battlefield if its mana value is 2 or less. Otherwise, put it into
    /// your hand", of a card found and sorted ([`Found::Sorted`]).
    pub(super) fn sorted(
        &mut self,
        player: Players,
        (put, it): (&str, &str),
        most: i8,
        (then, otherwise): (PutTo, PutTo),
    ) -> String {
        let first = self.put_to(player, then);
        let second = self.put_to(player, otherwise);
        format!(
            "{put} {it} {first} if its mana value is {most} or less. Otherwise, {put} {it} {second}"
        )
    }

    /// "Put it onto the battlefield tapped if it's a land card. Otherwise, put it into your
    /// hand", of a card found and placed by its type ([`Found::ByType`]).
    pub(super) fn by_type(
        &mut self,
        player: Players,
        (put, it): (&str, &str),
        places: &ByType,
    ) -> String {
        let kind = Kind::Card(None);
        let card = with_article(&self.noun(Filter::Types(places.types), kind).singular(kind));
        let first = self.put_to(player, places.matching);
        let second = self.put_to(player, places.otherwise);
        format!("{put} {it} {first} if it's {card}. Otherwise, {put} {it} {second}")
    }

    /// "Put it onto the battlefield with X additional +1/+1 counters on it"
    /// ([`Found::OntoBattlefieldWithCounted`]).
    pub(super) fn found_with_counted(
        &mut self,
        (put, it): (&str, &str),
        kind: crate::counter::CounterKind,
        count: Amount,
    ) -> String {
        let counters = self.additional_counter(kind, count, &[]);
        format!("{put} {it} onto the battlefield with {counters}")
    }

    /// "If it's an artifact card, you may put it onto the battlefield. Otherwise, put that card into
    /// your hand", of a card found ([`Found::MayEnterElseHand`]).
    pub(super) fn may_enter_else_hand(
        &mut self,
        player: Players,
        put: &str,
        types: crate::characteristics::Types,
    ) -> String {
        let kind = Kind::Card(None);
        let card = with_article(&self.noun(Filter::Types(types), kind).singular(kind));
        let they = if player == Players::You {
            "you"
        } else {
            "they"
        };
        let whose = self.possessive(player);
        format!(
            "If it's {card}, {they} may put it onto the battlefield. Otherwise, {put} that card \
             into {whose} hand"
        )
    }

    /// "You may put that card onto the battlefield tapped if [condition]. Otherwise, put that card
    /// into your hand", of a card found and revealed ([`Found::MayEnterTappedIfElseHand`]).
    pub(super) fn may_enter_tapped_if_else_hand(
        &mut self,
        player: Players,
        put: &str,
        condition: &Condition,
    ) -> String {
        let they = if player == Players::You {
            "You"
        } else {
            "They"
        };
        let whose = self.possessive(player);
        let cond = self.condition(*condition);
        format!(
            "{they} may put that card onto the battlefield tapped if {cond}. Otherwise, {put} \
             that card into {whose} hand"
        )
    }

    /// "Put it into your hand, then shuffle. You may put that card onto the battlefield instead of
    /// putting it into your hand if [condition]", of a card found and revealed
    /// ([`Found::MayEnterInsteadOfHandIf`]).
    pub(super) fn may_enter_instead_of_hand(
        &mut self,
        player: Players,
        (put, it): (&str, &str),
        shuffle: &str,
        condition: &Condition,
    ) -> String {
        let they = if player == Players::You {
            "You"
        } else {
            "They"
        };
        let whose = self.possessive(player);
        let cond = self.condition(*condition);
        format!(
            "{put} {it} into {whose} hand, then {shuffle}. {they} may put that card onto the \
             battlefield instead of putting it into {whose} hand if {cond}"
        )
    }

    /// "Put it into your hand, then shuffle. If [condition] and the revealed card is the chosen
    /// type, put that card onto the battlefield instead of putting it into your hand"
    /// ([`Found::EntersInsteadOfHandIf`]).
    pub(super) fn enters_instead_of_hand(
        &mut self,
        player: Players,
        (put, it): (&str, &str),
        shuffle: &str,
        (condition, filter): (&Condition, &Filter),
    ) -> String {
        let whose = self.possessive(player);
        let cond = self.condition(*condition);
        let is = if *filter == Filter::Chosen(ChosenKind::CreatureType) {
            "the chosen type".to_owned()
        } else {
            let card = Kind::Card(None);
            with_article(&self.noun(*filter, card).singular(card))
        };
        format!(
            "{put} {it} into {whose} hand, then {shuffle}. If {cond} and the revealed card is {is}, \
             {put} that card onto the battlefield instead of putting it into {whose} hand"
        )
    }

    /// "A card named Magnifying Glass and/or a card named Thinking Cap": up to one card of each
    /// of `kinds`, of a search of several zones.
    pub(super) fn one_of_each_of(&mut self, kinds: &[Filter]) -> String {
        let card = Kind::Card(None);
        let kinds: Vec<String> = (kinds.iter())
            .map(|&kind| with_article(&self.noun(kind, card).singular(card)))
            .collect();
        kinds.join(" and/or ")
    }

    /// A search for one card of each of `kinds`: "your library for a black card, a green
    /// card, and a blue card. Put those cards into your graveyard, then shuffle". `None` for
    /// any other search.
    pub(super) fn one_of_each(
        &mut self,
        player: Players,
        kinds: &[Filter],
        found: Found,
    ) -> Option<String> {
        let (reveal, into) = match found {
            Found::RevealOneOfEachToHand | Found::OneOfEach(PutTo::Hand { reveal: true }) => {
                ("Reveal those cards, put them", "hand")
            }
            Found::OneOfEach(PutTo::Battlefield { tapped: true }) => ("", "battlefield tapped"),
            Found::OneOfEach(PutTo::Battlefield { tapped: false }) => ("", "battlefield"),
            Found::OneOfEach(PutTo::Graveyard) => ("Put those cards", "graveyard"),
            Found::OneOfEach(_) => ("Put those cards", "hand"),
            Found::DifferentNamesOpponentSplit { .. }
            | Found::DifferentNamesOpponentSplitRestToHand { .. }
            | Found::DifferentNamesTargetSplitRestToHand { .. }
            | Found::DifferentNamesOpponentSplitToHand
            | Found::DifferentNamesOpponentShuffle { .. }
            | Found::DifferentNamesExileOpponentShuffles { .. }
            | Found::TappedSharingLandType
            | Found::DifferentNamesOntoBattlefieldTapped
            | Found::DifferentNamesOntoBattlefield
            | Found::OntoBattlefieldUpToTotal { .. }
            | Found::DifferentNamesRevealToHand
            | Found::RandomDistinctToHand { .. }
            | Found::DifferentQualityOpponentShuffles { .. }
            | Found::OntoBattlefieldTappedWithoutShuffle
            | Found::OntoBattlefieldWithoutShuffle
            | Found::KeepWithoutShuffle
            | Found::ToHand
            | Found::ItToHand
            | Found::RevealToHand
            | Found::RevealToHandOrGraveyard
            | Found::OntoBattlefield
            | Found::OntoBattlefieldAttachedToThis
            | Found::OntoBattlefieldAttachedToTarget
            | Found::OntoBattlefieldAttachedToPlayer(_)
            | Found::ThatCardOntoBattlefield
            | Found::OntoBattlefieldTapped
            | Found::OntoBattlefieldTappedOneUnderYou
            | Found::IntoGraveyard
            | Found::OnTopAfterShuffle
            | Found::RevealOnTopAfterShuffle
            | Found::Exile
            | Found::ExileAll
            | Found::ExileWithThis
            | Found::DifferentNamesExileWithThis
            | Found::Split { .. }
            | Found::SplitMany { .. }
            | Found::Sorted { .. }
            | Found::ByType(_)
            | Found::MayEnterElseHand(_)
            | Found::MayEnterTappedIfElseHand(_)
            | Found::MayEnterInsteadOfHandIf(_)
            | Found::EntersInsteadOfHandIf { .. }
            | Found::ExileCounting { .. }
            | Found::ExileFaceDown
            | Found::TappedWithCounters { .. }
            | Found::OntoBattlefieldWithCounted { .. }
            | Found::OntoBattlefieldWithCounters { .. } => return None,
        };
        let cards: Vec<String> = (kinds.iter())
            .map(|&kind| {
                let noun = self.noun(kind, Kind::Card(None));
                with_article(&noun.singular(Kind::Card(None)))
            })
            .collect();
        let cards = list(&cards, "and");
        let whose = self.possessive(player);
        // "A Forest card and a Plains card, put them onto the battlefield tapped, then shuffle".
        if let Found::OneOfEach(PutTo::Battlefield { .. }) = found {
            if kinds == BASIC_LAND_TYPES {
                return Some(format!(
                    "{whose} library for a land card of each basic land type, put those cards \
                     onto the {into}, then shuffle"
                ));
            }
            return Some(format!(
                "{whose} library for {cards}, put them onto the {into}, then shuffle"
            ));
        }
        Some(format!(
            "{whose} library for {cards}. {reveal} into {whose} {into}, then shuffle"
        ))
    }

    /// "Search its owner's graveyard, hand, and library for any number of cards with the same
    /// name as that card and exile them. Then that player shuffles." A search of the
    /// searcher's own zones reads as [`Ctx::search`] does: "exile them, then shuffle".
    #[allow(
        clippy::too_many_arguments,
        clippy::too_many_lines,
        reason = "one arm for each place a found card goes"
    )]
    pub(in crate::render) fn search_zones(
        &mut self,
        searcher: Players,
        owner: Players,
        zones: &[Zone],
        filter: Filter,
        count: Amount,
        found: Found,
        either: bool,
    ) -> Vec<String> {
        let several = !matches!(count, Amount::Fixed(1));
        let library = zones.contains(&Zone::Library);
        let own = owner == searcher;
        let search = self.clause(searcher, ("search", "searches"), |c| {
            // The owner is said first, so a target both name is "that card" in the filter.
            let whose = c.possessive(owner);
            let noun = c.noun(filter, Kind::Card(None));
            let (one, many) = (
                noun.singular(Kind::Card(None)),
                noun.plural(Kind::Card(None)),
            );
            let names: Vec<String> = zones.iter().map(|&z| zone_name(z).to_owned()).collect();
            let cards = c.count_of(count, &one, &many);
            // "A card named Magnifying Glass and/or a card named Thinking Cap".
            let one_of_each = match (found, filter) {
                (Found::OneOfEach(_), Filter::AnyOf(kinds)) => Some(c.one_of_each_of(kinds)),
                _ => None,
            };
            // "With that name", of the card exiled just before.
            let cards = if matches!(found, Found::ExileCounting { .. })
                && filter == Filter::SameNameAs(&Objects::Those)
            {
                "any number of cards with that name".to_owned()
            } else if found == Found::ExileAll {
                format!("all {many}")
            } else {
                cards
            };
            // The searcher needn't find what a hidden zone holds (see CR 701.23b).
            let cards = if let Some(cards) = one_of_each {
                cards
            } else if let Some(names) = either_name(filter)
                && !several
            {
                // "A card named Heart-Piercer Bow or Vial of Dragonfire".
                format!("a card named {}", list(&names, "or"))
            } else if matches!(count, Amount::Fixed(n) if n > 1 && n < u8::MAX)
                && filter != Filter::Any
            {
                format!("up to {cards}")
            } else {
                cards
            };
            if let Found::DifferentNamesOpponentShuffle { to_library } = found {
                let zones = list(&names, "and");
                return format!(
                    "{whose} {zones} for {}",
                    opponent_shuffle(&cards, &whose, to_library)
                );
            }
            // "A card named Forest, a card named [second], and a card named [third]. Reveal
            // those cards, put them into your hand", from every zone named.
            if !either
                && let (Found::OneOfEach(PutTo::Hand { reveal: true }), Filter::AnyOf(kinds)) =
                    (found, filter)
                && let Some(cards) = c.one_of_each(owner, kinds, Found::RevealOneOfEachToHand)
            {
                let zones = list(&names, "and");
                return cards.replacen(" library for ", &format!(" {zones} for "), 1);
            }
            // Nothing is said of the cards found: the instructions after move them and shuffle.
            if found == Found::KeepWithoutShuffle {
                let zones = list(&names, if either { "and/or" } else { "and" });
                return format!("{whose} {zones} for {cards}");
            }
            let it = if several { "them" } else { "it" };
            let found = match found {
                Found::OntoBattlefieldTappedWithoutShuffle
                | Found::OntoBattlefieldWithoutShuffle
                | Found::DifferentNamesOpponentSplit { .. }
                | Found::DifferentNamesOpponentSplitRestToHand { .. }
                | Found::DifferentNamesTargetSplitRestToHand { .. }
                | Found::DifferentNamesOpponentSplitToHand
                | Found::TappedSharingLandType
                | Found::DifferentNamesOntoBattlefieldTapped
                | Found::DifferentNamesOntoBattlefield
                | Found::OntoBattlefieldUpToTotal { .. }
                | Found::DifferentNamesRevealToHand
                | Found::RandomDistinctToHand { .. }
                | Found::DifferentQualityOpponentShuffles { .. }
                | Found::DifferentNamesExileWithThis
                | Found::DifferentNamesExileOpponentShuffles { .. }
                | Found::Sorted { .. }
                | Found::ByType(_)
                | Found::RevealToHandOrGraveyard
                | Found::MayEnterElseHand(_)
                | Found::MayEnterTappedIfElseHand(_)
                | Found::MayEnterInsteadOfHandIf(_)
                | Found::EntersInsteadOfHandIf { .. }
                | Found::TappedWithCounters { .. }
                | Found::OntoBattlefieldWithCounters { .. } => unreachable!("library search only"),
                Found::OntoBattlefieldWithCounted { kind, count } => {
                    let put = c.verb("put", "puts");
                    c.found_with_counted((put, it), kind, *count)
                }
                Found::DifferentNamesOpponentShuffle { .. } | Found::KeepWithoutShuffle => {
                    unreachable!("worded above")
                }
                Found::OneOfEach(to) => {
                    let place = c.put_to(searcher, to);
                    format!("{} {it} {place}", c.verb("put", "puts"))
                }
                Found::Exile
                | Found::ExileAll
                | Found::ExileWithThis
                | Found::ExileCounting { .. } => {
                    format!("{} {it}", c.verb("exile", "exiles"))
                }
                Found::ExileFaceDown => format!("{} {it} face down", c.verb("exile", "exiles")),
                Found::ToHand | Found::ItToHand => {
                    format!("{} {it} into {whose} hand", c.verb("put", "puts"))
                }
                Found::RevealToHand | Found::RevealOneOfEachToHand => format!(
                    "{} {it}, {} {it} into {whose} hand",
                    c.verb("reveal", "reveals"),
                    c.verb("put", "puts")
                ),
                Found::OntoBattlefield => {
                    format!("{} {it} onto the battlefield", c.verb("put", "puts"))
                }
                Found::ThatCardOntoBattlefield => {
                    let that = if several { "those cards" } else { "that card" };
                    // "Search target opponent's library ... Put that card onto the battlefield under
                    // your control": the searcher controls it, whoever owns it.
                    let control = if own || searcher != Players::You {
                        ""
                    } else {
                        " under your control"
                    };
                    let put = c.verb("put", "puts");
                    format!("{put} {that} onto the battlefield{control}")
                }
                Found::OntoBattlefieldTapped | Found::OntoBattlefieldTappedOneUnderYou => {
                    format!("{} {it} onto the battlefield tapped", c.verb("put", "puts"))
                }
                Found::OntoBattlefieldAttachedToThis
                | Found::OntoBattlefieldAttachedToTarget
                | Found::OntoBattlefieldAttachedToPlayer(_) => {
                    let put = c.verb("put", "puts");
                    c.attached(found, put, (it, it))
                }
                Found::Split { .. } | Found::SplitMany { .. } => {
                    let put = c.verb("put", "puts");
                    c.found_split(owner, found, put, count)
                }
                Found::IntoGraveyard => {
                    format!("{} {it} into {whose} graveyard", c.verb("put", "puts"))
                }
                Found::OnTopAfterShuffle | Found::RevealOnTopAfterShuffle => {
                    let zones = list(&names, "and");
                    let search = format!("{whose} {zones} for {cards}");
                    let search = if found == Found::RevealOnTopAfterShuffle {
                        format!("{search}, {} {it}", c.verb("reveal", "reveals"))
                    } else {
                        search
                    };
                    let put = c.verb("put", "puts");
                    let that = if several { "those cards" } else { "that card" };
                    return if own {
                        let shuffle = c.verb("shuffle", "shuffles");
                        let order = in_any_order(several);
                        format!("{search}, then {shuffle} and {put} {that} on top{order}")
                    } else {
                        format!(
                            "{search}, then {whose} library is shuffled and {that} placed on top"
                        )
                    };
                }
            };
            let zones = list(&names, "and");
            if either {
                return either_search((&whose, &names, &cards), &found, searcher == Players::You);
            }
            if own && library {
                let shuffle = c.verb("shuffle", "shuffles");
                format!("{whose} {zones} for {cards}, {found}, then {shuffle}")
            } else {
                format!("{whose} {zones} for {cards} and {found}")
            }
        });
        // "Exile them, then cast those cards": later instructions name what was found.
        self.plural = several;
        if let Found::ExileCounting { from } = found {
            self.counted_exile = Some(from);
        }
        let mut clauses = vec![search];
        if library
            && !own
            && !matches!(
                found,
                Found::DifferentNamesOpponentShuffle { .. } | Found::KeepWithoutShuffle
            )
            && !matches!(
                found,
                Found::OnTopAfterShuffle | Found::RevealOnTopAfterShuffle
            )
        {
            // The owner was named in the search, so the shuffle refers back to them.
            clauses.push("then that player shuffles".to_owned());
        }
        clauses
    }
}

/// Several cards put on top of a library go there in the order their owner likes (CR 401.4).
pub(super) const fn in_any_order(several: bool) -> &'static str {
    if several { " in any order" } else { "" }
}

/// The names of a filter that accepts a card by any of several names, and by nothing else.
pub(super) fn either_name(filter: Filter) -> Option<Vec<String>> {
    let Filter::AnyOf(kinds) = filter else {
        return None;
    };
    (kinds.iter())
        .map(|kind| match kind {
            Filter::Named(name) => Some((*name).to_owned()),
            _ => None,
        })
        .collect()
}

/// "Up to four creature cards with different names that each have mana value X or less and
/// reveal them. An opponent chooses two of those cards. Shuffle the chosen cards into your
/// library and put the rest onto the battlefield", after the zones searched.
pub(super) fn opponent_shuffle(cards: &str, whose: &str, to_library: u8) -> String {
    let cards = match cards.split_once(" with mana value ") {
        Some((head, value)) => {
            format!("{head} with different names that each have mana value {value}")
        }
        None => format!("{cards} with different names"),
    };
    let n = super::super::words::number(to_library);
    format!(
        "{cards} and reveal them. An opponent chooses {n} of those cards. Shuffle the chosen \
         cards into {whose} library and put the rest onto the battlefield"
    )
}

/// "Up to four land cards with different names and reveal them. An opponent chooses two of those
/// cards. Put the chosen cards into your graveyard and the rest into your hand. Then shuffle",
/// after the zone searched: `found` says where the rest goes.
pub(super) fn opponent_split(
    found: Found,
    to_graveyard: u8,
    cards: &str,
    whose: &str,
    shuffle: &str,
) -> String {
    let n = super::super::words::number(to_graveyard);
    let chooser = if matches!(found, Found::DifferentNamesTargetSplitRestToHand { .. }) {
        "Target opponent"
    } else {
        "An opponent"
    };
    let rest = if matches!(
        found,
        Found::DifferentNamesOpponentSplitRestToHand { .. }
            | Found::DifferentNamesTargetSplitRestToHand { .. }
    ) {
        format!("into {whose} hand. Then {shuffle}")
    } else {
        format!("onto the battlefield tapped, then {shuffle}")
    };
    format!(
        "{cards} with different names and reveal them. {chooser} chooses {n} of those cards. \
         Put the chosen cards into {whose} graveyard and the rest {rest}"
    )
}
