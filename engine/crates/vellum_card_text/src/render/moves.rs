//! Templates for instructions that move an object by what happens to it: it is countered,
//! destroyed, returned, put into a graveyard, or found by a search of a library or outside
//! the game. Where it goes is named by `zones.rs`'s words for a zone and its owner.

mod search;

use super::Ctx;
use super::filters::{Kind, zone_name};
use super::words::{counted, list, with_article};
use super::zones::{either_search, owners};
use crate::counter::CounterKind;
use crate::effect::{
    Amount, Effect, Found, LibraryOrder, LibraryRest, Objects, Players, Quality, Regeneration,
};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::trigger::{Act, TriggerEvent};

impl Ctx {
    /// "Look at the top four cards of your library. Exile one of them face down and put the rest
    /// on the bottom of your library in a random order.", or of another player's library, "look
    /// at the top nine cards of target opponent's library, exile two of them face down, then
    /// put the rest on the bottom of their library in a random order", or of all it looks at, "looks
    /// at the top card of that player's library and exiles it face down".
    pub(super) fn dig_face_down(
        &mut self,
        player: Players,
        library: Option<&'static Players>,
        look: Amount,
        n: u8,
        rest: LibraryRest,
    ) -> Vec<String> {
        let cards = super::words::number(n);
        self.plural = n != 1;
        if let Some(&library) = library {
            return vec![self.clause(player, ("look", "looks"), |c| {
                let top = c.top_cards(library, look);
                let exile = c.verb("exile", "exiles");
                // With every card exiled, there is no rest to put anywhere.
                if look == Amount::Fixed(n) {
                    let them = if n == 1 { "it" } else { "them" };
                    return format!("at {top} and {exile} {them} face down");
                }
                let put = c.verb("put", "puts");
                let rest = dig_rest_place(rest, "their");
                format!("at {top}, {exile} {cards} of them face down, then {put} the rest {rest}")
            })];
        }
        let looks = self.clause(player, ("look", "looks"), |c| {
            format!("at {}", c.top_cards(player, look))
        });
        let exile = self.clause(player, ("exile", "exiles"), |c| {
            let put = c.verb("put", "puts");
            let library = c.possessive(player);
            let rest = dig_rest_place(rest, &library);
            format!("{cards} of them face down and {put} the rest {rest}")
        });
        vec![looks, exile]
    }

    /// "Counter target spell. If that spell is countered this way, exile it instead of
    /// putting it into its owner's graveyard." (Or "put it on top of its owner's library
    /// instead of into that player's graveyard.")
    pub(super) fn counter_into(&mut self, spells: Objects, zone: Zone) -> Vec<String> {
        let counter = self.acts(("counter", "counters"), spells, "");
        let second = match zone {
            Zone::Exile => {
                "if that spell is countered this way, exile it instead of putting it into its \
                 owner's graveyard"
                    .to_owned()
            }
            Zone::Library => {
                "if that spell is countered this way, put it on top of its owner's library \
                 instead of into that player's graveyard"
                    .to_owned()
            }
            other @ (Zone::Hand
            | Zone::Battlefield
            | Zone::Graveyard
            | Zone::Stack
            | Zone::Nowhere
            | Zone::Merged
            | Zone::Command) => format!(
                "if that spell is countered this way, put it into its owner's {} instead of \
                 putting it into its owner's graveyard",
                zone_name(other)
            ),
        };
        vec![counter, second]
    }

    /// "Destroy target creature", with "It can't be regenerated" when no shield applies.
    pub(super) fn destroy(&mut self, objects: Objects, regeneration: Regeneration) -> Vec<String> {
        let destroy = self.acts(("destroy", "destroys"), objects, "");
        match regeneration {
            Regeneration::Allowed => vec![destroy],
            Regeneration::Forbidden => vec![destroy, self.not_regenerated(objects)],
        }
    }

    /// "It can't be regenerated", or "They can't be regenerated" after several
    /// ([CR 701.19c](https://yawgatog.com/resources/magic-rules/#R70119c)). An overload card's
    /// text serves both of its spells, so it names what was destroyed instead of using a
    /// pronoun that "each" would make wrong: "A creature destroyed this way can't be
    /// regenerated."
    fn not_regenerated(&mut self, objects: Objects) -> String {
        let overloaded = self.face.is_some_and(|face| {
            face.casting.iter().any(|option| {
                matches!(
                    option,
                    crate::CastingOption::Rewritten {
                        keyword: crate::RewritingKeyword::Overload,
                        ..
                    }
                )
            })
        });
        if overloaded
            && let Objects::Target(n) = objects
            && let Some(&spec) = self.targets.get(n.index())
        {
            let noun = self.target_noun(spec);
            return format!(
                "{} destroyed this way can't be regenerated",
                with_article(&noun)
            );
        }
        let they = if self.is_plural(objects) {
            "they"
        } else {
            "it"
        };
        format!("{they} can't be regenerated")
    }

    /// "Put a card from among those cards into your hand", of the cards milled before.
    fn milled_card_to_hand(&mut self, bounce: &Effect) -> Option<String> {
        if !matches!(bounce, Effect::ReturnToHand(Objects::Those)) {
            return None;
        }
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        Some("put a card from among those cards into your hand".to_owned())
    }

    /// A player chooses a permanent they control, then returns it to its owner's hand.
    pub(super) fn chosen_return_to_hand(
        &mut self,
        choose: &Effect,
        bounce: &Effect,
    ) -> Option<String> {
        let Effect::Choose {
            player,
            among,
            optional,
            hidden: false,
            ..
        } = choose
        else {
            return None;
        };
        // "Put your commander into your hand from the command zone", as Command Beacon says
        // ([`crate::phrases::PUT_YOUR_COMMANDER_INTO_YOUR_HAND`]).
        if *among == crate::your_commander_in_command_zone()
            && matches!(bounce, Effect::ReturnToHand(Objects::Those))
        {
            return Some("put your commander into your hand from the command zone".to_owned());
        }
        if *among == Objects::Carried
            && let Some(clause) = self.dealer_return(*player, *optional, bounce)
        {
            return Some(clause);
        }
        // "Whenever you manifest dread, put a card you put into your graveyard this way into your
        // hand": the trigger records one card, or two.
        if *among == Objects::TriggeredOn
            && !optional
            && matches!(bounce, Effect::ReturnToHand(Objects::Those))
            && let Some(TriggerEvent::Acts(acts)) = self.trigger.map(|trigger| trigger.event)
            && acts.has(Act::ManifestsDread)
        {
            return Some(
                "put a card you put into your graveyard this way into your hand".to_owned(),
            );
        }
        if (*among, *optional, *player) == (Objects::Milled, false, Players::You) {
            return self.milled_card_to_hand(bounce);
        }
        let (among, other) = if let Objects::Other(inner) = *among {
            (*inner, true)
        } else {
            (*among, false)
        };
        // "Return another permanent card from your graveyard to your hand", where the instruction
        // before may have put one there.
        let (among, another) = if let Objects::ExceptThoseOf(inner, &Players::You) = among {
            (*inner, true)
        } else {
            (among, false)
        };
        // "Return a permanent card from your graveyard to your hand": a choice, not a target.
        if let Objects::InZoneOf {
            zone: Zone::Graveyard,
            players: &Players::You,
            filter,
        } = among
            && *player == Players::You
            && !other
            && matches!(bounce, Effect::ReturnToHand(Objects::Those))
        {
            self.discarded = None;
            self.those_named = None;
            self.plural = false;
            self.may |= optional;
            return Some(self.clause(*player, ("return", "returns"), |ctx| {
                let kind = Kind::Card(None);
                let noun = ctx.noun(filter, kind);
                let card = if another {
                    format!("another {}", noun.singular(kind))
                } else {
                    noun.indefinite(kind)
                };
                format!("{card} from your graveyard to your hand")
            }));
        }
        if another {
            return None;
        }
        let Objects::InZoneOf {
            zone: Zone::Battlefield,
            players,
            filter,
        } = among
        else {
            return None;
        };
        if *player != *players || !matches!(bounce, Effect::ReturnToHand(Objects::Those)) {
            return None;
        }
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        self.may |= optional;
        Some(self.clause(*player, ("return", "returns"), |ctx| {
            let kind = Kind::Permanent;
            let noun = ctx.noun(filter, kind);
            let perm = if other {
                format!("another {}", noun.singular(kind))
            } else {
                noun.indefinite(kind)
            };
            let control = if *player == Players::You {
                "you control"
            } else {
                "they control"
            };
            format!("{perm} {control} to its owner's hand")
        }))
    }

    /// Ad Nauseam and Pain Seer: "Reveal the top card of your library and put that card into
    /// your hand." The card is in its owner's library, and the hand it goes to is the
    /// owner's, who is the player who revealed it.
    pub(super) fn revealed_top_into_hand(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            Effect::Reveal(Objects::LibraryTop {
                players: &Players::You,
                count: &Amount::Fixed(1),
            }),
            Effect::ReturnToHand(Objects::Those),
            ..,
        ] = effects
        else {
            return None;
        };
        self.discarded = None;
        self.those_named = None;
        self.plural = false;
        self.revealed_card = true;
        Some(vec![
            "reveal the top card of your library and put that card into your hand".to_owned(),
        ])
    }

    /// Whether the face exiles cards with this object by more than one instruction, so that
    /// "the exiled cards" may be several.
    fn exiles_several(&self) -> bool {
        let exiles = std::cell::Cell::new(0);
        for ability in self.face.into_iter().flat_map(|face| face.abilities) {
            if let crate::Behavior::Data(effect) = ability.body() {
                effect.any(&|instruction| {
                    if matches!(instruction, Effect::ExileLinked(_))
                        || exiles_by_search(instruction)
                    {
                        exiles.set(exiles.get() + 1);
                    }
                    false
                });
            }
        }
        exiles.get() > 1
    }

    /// Whether a search of the face exiles a card with this object ([`Found::ExileWithThis`],
    /// or [`Found::ExileFaceDown`]).
    pub(in crate::render) fn searches_into_exile(&self) -> bool {
        let mut abilities = self.face.into_iter().flat_map(|face| face.abilities);
        abilities.any(|ability| {
            matches!(ability.body(), crate::Behavior::Data(effect) if effect.any(&exiles_by_search))
        })
    }

    /// Whether an additional cost of the face exiles an object, which is exiled with the permanent
    /// its spell becomes (see CR 607.2q).
    fn cost_exiles(&self) -> bool {
        (self.face.into_iter().flat_map(|face| face.additional_cost))
            .any(|part| matches!(part, crate::CostPart::Chosen(crate::CostAction::Exile, _)))
    }

    /// "Return target creature to its owner's hand".
    pub(super) fn return_to_hand(&mut self, objects: Objects) -> Vec<String> {
        self.note_returned(objects);
        // "If it's a creature card, put it into your hand": the card revealed from your library.
        if objects == Objects::Those && self.revealed_yours {
            return vec![self.acts(("put", "puts"), objects, " into your hand")];
        }
        if let Some(said) =
            (self.return_several_to_hand(objects)).or_else(|| self.put_milled_into_hand(objects))
        {
            return vec![said];
        }
        // "Return this card from your graveyard to your hand": a card goes to its
        // owner's graveyard (CR 404.1), so "your" names the card's owner.
        if objects == Objects::This && self.in_graveyard {
            return vec![self.acts(
                ("return", "returns"),
                objects,
                " from your graveyard to your hand",
            )];
        }
        // "Return target land card from your graveyard to your hand": the cards a target in
        // its controller's own graveyard names are theirs.
        if self.own_graveyard_target(objects)
            || self.put_into_your_graveyard(objects)
            || self.own_exiled_target(objects)
        {
            return vec![self.acts(("return", "returns"), objects, " to your hand")];
        }
        // "Return the exiled card to its owner's hand", as Ugin's Labyrinth says of the card its
        // imprint ability exiled.
        if objects == Objects::ExiledWithThis {
            // Its cost exiled one of them (Fear of Abduction).
            if self.cost_exiles() {
                return vec!["put each card exiled with it into its owner's hand".to_owned()];
            }
            if self.searches_into_exile() {
                let rest = |_: &mut Self| "the exiled card into its owner's hand".to_owned();
                return vec![self.clause(Players::You, ("put", "puts"), rest)];
            }
            if self.exiles_several() {
                return vec!["return the exiled cards to their owners' hands".to_owned()];
            }
            return vec!["return the exiled card to its owner's hand".to_owned()];
        }
        // A card of yours that was exiled is put into your hand, not returned: "Put the exiled
        // card into your hand if it wasn't cast this way."
        if objects == Objects::Each
            && let Some(each) = &self.each
            && each.yours
        {
            return vec![format!("put {} into your hand", each.reference)];
        }
        // "Choose two target creatures controlled by different players. Return those creatures
        // to their owners' hands."
        if let Objects::Target(spec) = objects
            && (self.targets.get(spec.index()))
                .is_some_and(|spec| spec.different == Some(Quality::Controller))
        {
            let chosen = self.objects(objects);
            return vec![
                format!("choose {chosen}"),
                "return those creatures to their owners' hands".to_owned(),
            ];
        }
        let to = if self.is_plural(objects) && self.all_you_control(objects) {
            "their owner's hand".to_owned()
        } else {
            owners(self.is_plural(objects), "hand")
        };
        vec![self.acts(("return", "returns"), objects, &format!(" to {to}"))]
    }

    /// "Return that card to the battlefield", with "transformed" for its back face
    /// and a controller when the text names one.
    pub(super) fn return_to_battlefield(
        &mut self,
        objects: Objects,
        transformed: bool,
        under: Option<Players>,
    ) -> Vec<String> {
        let how = if transformed { " transformed" } else { "" };
        self.returned(objects, how, under)
    }

    /// [`Ctx::return_to_battlefield`], where `how` is how the cards enter: " transformed", " tapped
    /// and transformed" or nothing.
    fn returned(&mut self, objects: Objects, how: &str, under: Option<Players>) -> Vec<String> {
        let transformed = !how.is_empty();
        // "Return this card from your graveyard to the battlefield": a card goes to its
        // owner's graveyard (CR 404.1), and a triggered ability of an object with no
        // controller is its owner's (CR 113.8), so "your" names the card's owner, under whose
        // control it returns.
        if objects == Objects::This && self.in_graveyard && !transformed {
            let rest = " from your graveyard to the battlefield";
            return vec![self.acts(("return", "returns"), objects, rest)];
        }
        // "Each player returns to the battlefield all cards they own exiled with it" (Parallax
        // Wave, Parallax Tide): the cards exiled with this permanent that any player owns, each
        // returning under its owner's control.
        if under.is_none()
            && !transformed
            && let Objects::Matching(Objects::ExiledWithThis, Filter::Owned(Players::EachPlayer)) =
                objects
        {
            return vec![
                "each player returns to the battlefield all cards they own exiled with it"
                    .to_owned(),
            ];
        }
        // "Return target creature card from your graveyard to the battlefield": a permanent
        // enters under the control of the player who put it there unless the effect says
        // otherwise (CR 110.2), and a card from your own graveyard is yours.
        let implicit_owner = under.is_none() && self.own_graveyard_target(objects);
        let plural = self.is_plural(objects);
        let clause = self.acts(("return", "returns"), objects, "").replacen(
            " in all graveyards",
            " from all graveyards",
            1,
        );
        let control = match under {
            Some(player) => format!("{} control", self.possessive(player)),
            None if implicit_owner => return vec![format!("{clause} to the battlefield{how}")],
            None => owners(plural, "control"),
        };
        vec![format!("{clause} to the battlefield{how} under {control}")]
    }

    /// "Return it to the battlefield transformed under its owner's control". With counters,
    /// Oracle text says "put": "put it onto the battlefield transformed under its owner's
    /// control with a finality counter on it".
    pub(super) fn return_transformed(
        &mut self,
        cards: Objects,
        tapped: bool,
        under: Option<Players>,
        counters: Option<(CounterKind, u8)>,
    ) -> Vec<String> {
        let Some((kind, n)) = counters else {
            let how = if tapped {
                " tapped and transformed"
            } else {
                " transformed"
            };
            return self.returned(cards, how, under);
        };
        let name = kind.name();
        let what = counted(n, &format!("{name} counter"), &format!("{name} counters"));
        let plural = self.is_plural(cards);
        let control = under.map_or_else(
            || owners(plural, "control"),
            |player| format!("{} control", self.possessive(player)),
        );
        let on = if plural { "each of them" } else { "it" };
        // "Return it to the battlefield tapped and transformed under its owner's control with
        // three time counters on it" (Ojer Pakpatiq, Deepest Epoch).
        if tapped {
            let rest = format!(
                " to the battlefield tapped and transformed under {control} with {what} on {on}"
            );
            return vec![self.acts(("return", "returns"), cards, &rest)];
        }
        let rest = format!(" onto the battlefield transformed under {control} with {what} on {on}");
        vec![self.acts(("put", "puts"), cards, &rest)]
    }

    /// "Exile Shiva, then return it to the battlefield", the last chapter of a Saga that
    /// returns itself. It names no controller: a returned card is its owner's by default.
    pub(super) fn chapter_self_return(&mut self, effect: &Effect, next: &Effect) -> Option<String> {
        (self.ability.is_some_and(|a| a.chapter_numbers().is_some())
            && matches!(effect, Effect::Exile(Objects::This))
            && matches!(next, Effect::ReturnToBattlefield(Objects::Those)))
        .then(|| {
            format!(
                "{}, then return it to the battlefield",
                self.effect(effect).join(". ")
            )
        })
    }

    /// "Put target card into its owner's graveyard".
    pub(super) fn put_into_graveyard(&mut self, objects: Objects) -> Vec<String> {
        let to = if objects == Objects::Those && self.revealed_yours {
            "your graveyard".to_owned()
        } else {
            owners(self.is_plural(objects), "graveyard")
        };
        vec![self.acts(("put", "puts"), objects, &format!(" into {to}"))]
    }

    /// "An instant card or a card with flash": one card of a type or of a keyword is two
    /// phrases, each with its article.
    fn card_or_card_with(&mut self, filter: Filter, count: Amount) -> Option<String> {
        let Filter::AnyOf(kinds) = filter else {
            return None;
        };
        let keyword = |kind: &Filter| matches!(kind, Filter::Keywords(_));
        if count != Amount::Fixed(1) || !kinds.iter().any(keyword) || kinds.iter().all(keyword) {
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
    pub(super) fn search(
        &mut self,
        player: Players,
        filter: Filter,
        count: Amount,
        found: Found,
    ) -> Vec<String> {
        let several = !matches!(count, Amount::Fixed(1));
        let optional = self.may;
        self.exiled_one = !several && exiles(found);
        // A player searches their own library, so what you find is yours.
        self.those_yours = player == Players::You;
        vec![self.clause(player, ("search", "searches"), |c| {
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
            let cards = if let Some(each) = c.card_or_card_with(filter, count) {
                each
            } else if matches!(count, Amount::Carried | Amount::ThatMany)
                || matches!(count, Amount::Fixed(n) if n > 1 && n != u8::MAX)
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
                Found::DifferentNamesOpponentSplit { to_graveyard } => {
                    let n = super::words::number(to_graveyard);
                    return format!("{library} library for {cards} with different names and reveal them. An opponent chooses {n} of those cards. Put the chosen cards into {library} graveyard and the rest onto the battlefield tapped, then {shuffle}");
                }
                Found::OnTopAfterShuffle => {
                    return format!(
                        "{library} library for {cards}, then {shuffle} and {put} {that} on top"
                    );
                }
                Found::RevealOnTopAfterShuffle => {
                    let reveal = verb("reveal", "reveals");
                    return format!(
                        "{library} library for {cards}, {reveal} {it}, then {shuffle} and {put} {that} on top"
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
                Found::OntoBattlefield => {
                    format!("{put} {it} onto the battlefield")
                }
                Found::ThatCardOntoBattlefield => {
                    format!("{put} {that} onto the battlefield")
                }
                Found::OntoBattlefieldTapped => {
                    format!("{put} {it} onto the battlefield tapped")
                }
                Found::DifferentNamesExileWithThis => {
                    let exile = verb("exile", "exiles");
                    return format!("{library} library for {cards} that have different names, {exile} {it}, then {shuffle}");
                }
                Found::DifferentNamesOntoBattlefieldTapped => {
                    // "Up to two basic land cards and/or Town cards with different names".
                    let cards = format!("up to {}", c.count_of(count, &one, &many));
                    return format!("{library} library for {cards} with different names, {put} {it} onto the battlefield tapped, then {shuffle}");
                }
                Found::Split { .. } | Found::SplitMany { .. } => {
                    c.found_split(player, found, put, count)
                }
                Found::Exile | Found::ExileWithThis => {
                    format!("{} {it}", verb("exile", "exiles"))
                }
                Found::ExileFaceDown => format!("{} {it} face down", verb("exile", "exiles")),
                Found::TappedWithCounters { kind, count } => {
                    let name = kind.name();
                    let counters = counted(count, &format!("{name} counter"), &format!("{name} counters"));
                    format!("{put} {it} onto the battlefield tapped with {counters} on {it}")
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
                Found::ByType(places) => {
                    let reveal = verb("reveal", "reveals");
                    let sorted = c.by_type(player, (put, it), &places);
                    return format!("{library} library for {cards} and {reveal} {it}. {sorted}. Then {shuffle}");
                }
            };
            format!("{library} library for {cards}, {found}, then {shuffle}")
        })]
    }

    /// "Search its owner's graveyard, hand, and library for any number of cards with the same
    /// name as that card and exile them. Then that player shuffles." A search of the
    /// searcher's own zones reads as [`Ctx::search`] does: "exile them, then shuffle".
    #[allow(
        clippy::too_many_arguments,
        clippy::too_many_lines,
        reason = "one arm for each place a found card goes"
    )]
    pub(super) fn search_zones(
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
            } else {
                cards
            };
            // The searcher needn't find what a hidden zone holds (see CR 701.23b).
            let cards = if let Some(cards) = one_of_each {
                cards
            } else if matches!(count, Amount::Fixed(n) if n > 1 && n < u8::MAX) {
                format!("up to {cards}")
            } else {
                cards
            };
            let it = if several { "them" } else { "it" };
            let found = match found {
                Found::OntoBattlefieldTappedWithoutShuffle
                | Found::DifferentNamesOpponentSplit { .. }
                | Found::DifferentNamesOntoBattlefieldTapped
                | Found::DifferentNamesExileWithThis
                | Found::Sorted { .. }
                | Found::ByType(_)
                | Found::TappedWithCounters { .. } => unreachable!("library search only"),
                Found::OneOfEach(to) => {
                    let place = c.put_to(searcher, to);
                    format!("{} {it} {place}", c.verb("put", "puts"))
                }
                Found::Exile | Found::ExileWithThis | Found::ExileCounting { .. } => {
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
                    format!("{} {that} onto the battlefield", c.verb("put", "puts"))
                }
                Found::OntoBattlefieldTapped => {
                    format!("{} {it} onto the battlefield tapped", c.verb("put", "puts"))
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
                        format!("{search}, then {shuffle} and {put} {that} on top")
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
                Found::OnTopAfterShuffle | Found::RevealOnTopAfterShuffle
            )
        {
            // The owner was named in the search, so the shuffle refers back to them.
            clauses.push("then that player shuffles".to_owned());
        }
        clauses
    }

    /// "You may reveal a sorcery card you own from outside the game and put it into your
    /// hand."
    pub(super) fn wish(&mut self, filter: Filter) -> Vec<String> {
        self.may = true;
        vec![self.clause(Players::You, ("reveal", "reveals"), |c| {
            let noun = c.noun(filter, Kind::Card(None)).singular(Kind::Card(None));
            format!(
                "{} you own from outside the game and put it into your hand",
                with_article(&noun)
            )
        })]
    }
}

/// The destination of cards left over from a dig.
pub(super) fn dig_rest_place(rest: LibraryRest, library: &str) -> String {
    match rest {
        LibraryRest::Bottom(LibraryOrder::Any) => {
            format!("on the bottom of {library} library in any order")
        }
        LibraryRest::Bottom(LibraryOrder::Random) => {
            format!("on the bottom of {library} library in a random order")
        }
        LibraryRest::Top => format!("on top of {library} library in any order"),
        LibraryRest::Graveyard => format!("into {library} graveyard"),
        LibraryRest::Exile => "into exile".to_owned(),
        LibraryRest::Shuffled => format!("back into {library} library"),
    }
}

/// Whether `instruction` is a search that exiles what it finds with its source.
fn exiles_by_search(instruction: &Effect) -> bool {
    matches!(
        instruction,
        Effect::Search {
            found: Found::ExileWithThis | Found::DifferentNamesExileWithThis | Found::ExileFaceDown,
            ..
        } | Effect::SearchZones {
            found: Found::ExileWithThis | Found::ExileFaceDown,
            ..
        }
    )
}

/// Whether what is found goes to exile.
const fn exiles(found: Found) -> bool {
    matches!(
        found,
        Found::Exile
            | Found::ExileWithThis
            | Found::DifferentNamesExileWithThis
            | Found::ExileFaceDown
    )
}
