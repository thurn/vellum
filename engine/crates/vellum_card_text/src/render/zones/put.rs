//! Templates for where looked-at, revealed and found cards go ([`PutTo`]): Collected
//! Company's "Put up to two creature cards with mana value 3 or less from among them onto the
//! battlefield", Hermit Druid's "Put that card into your hand and all other cards revealed
//! this way into your graveyard" and Cultivate's "put one onto the battlefield tapped and the
//! other into your hand".

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::moves::dig_rest_place;
use super::super::named::unmarked;
use super::super::words::{
    a_types, capitalized, keywords, list, number, possessive, types, with_article,
};
use super::owners;
use crate::Types;
use crate::continuous::Modification;
use crate::effect::{
    Amount, Attacking, Choose, Defenders, Effect, Found, LibraryRest, Objects, Players, PutOnto,
    PutTo, Quality, Revealed,
};
use crate::filter::Filter;
use crate::ids::ZoneSet;

impl Ctx {
    /// "The owner of target creature or enchantment puts it into their library second from the
    /// top or on the bottom": what each object's owner does with it, at a place they choose.
    pub(super) fn owner_puts(&mut self, objects: Objects, plural: bool, place: &str) -> String {
        let (owner, library) = if plural {
            ("the owners of", "libraries")
        } else {
            ("the owner of", "library")
        };
        let (puts, it) = if plural {
            ("put", "them")
        } else {
            ("puts", "it")
        };
        let what = self.objects(objects);
        self.plural = plural;
        self.other_subject = true;
        format!("{owner} {what} {puts} {it} into their {library} {place}")
    }

    /// "The owner of target creature puts it on their choice of the top or bottom of their
    /// library", or "choose up to one target creature spell. Its owner puts it ..." of a
    /// target that may be left out, or one an earlier instruction named.
    pub(super) fn owner_chooses_the_end(&mut self, objects: Objects, plural: bool) -> Vec<String> {
        let mut clauses = Vec::new();
        let what = self.objects(objects);
        let named = matches!(what.as_str(), "it" | "them");
        let spec = match objects {
            Objects::Target(n) if !named => self.targets.get(n.index()),
            _ => None,
        };
        let (puts, them) = if plural {
            ("put", "them")
        } else {
            ("puts", "it")
        };
        let (whose, it) = match spec {
            Some(spec)
                if spec.kind == crate::TargetKind::SpellOrPermanent
                    && matches!(spec.filter, Filter::ColorWords(_))
                    && !plural =>
            {
                clauses.push(format!("choose {what}"));
                ("its owner".to_owned(), "it".to_owned())
            }
            // "Target creature's owner", where a longer description reads "the owner of".
            Some(spec)
                if !spec.optional
                    && !plural
                    && matches!(
                        what.as_str(),
                        "target creature" | "target artifact or creature"
                    ) =>
            {
                (format!("{what}'s owner"), them.to_owned())
            }
            Some(spec) if !spec.optional => {
                let owner = if plural {
                    "the owners of"
                } else {
                    "the owner of"
                };
                (format!("{owner} {what}"), them.to_owned())
            }
            Some(_) => {
                clauses.push(format!("choose {what}"));
                ("its owner".to_owned(), "it".to_owned())
            }
            None => {
                let owner = if plural { "their owners" } else { "its owner" };
                (owner.to_owned(), what)
            }
        };
        let library = if plural && spec.is_some_and(|spec| !spec.optional) {
            "libraries"
        } else {
            "library"
        };
        clauses.push(format!(
            "{whose} {puts} {it} on their choice of the top or bottom of their {library}"
        ));
        self.plural = plural;
        self.other_subject |= spec.is_some_and(|spec| !spec.optional);
        clauses
    }

    /// The pick of a [`crate::Taken::Choose`] that no older wording covers: "put up to two
    /// creature cards with mana value 3 or less from among them onto the battlefield", "you
    /// may put a land card from among them onto the battlefield tapped", "exile any number of
    /// them".
    pub(in crate::render) fn dig_choose(&mut self, player: Players, choose: Choose) -> String {
        self.dig_choose_up_to(player, choose, None)
    }

    /// [`Self::dig_choose`] of at most `amount` cards: "up to X artifact and/or creature cards".
    pub(in crate::render) fn dig_choose_amount(
        &mut self,
        player: Players,
        choose: Choose,
        amount: Amount,
    ) -> String {
        // Two, so the words are plural.
        let choose = Choose { count: 2, ..choose };
        let amount = self.amount(amount);
        self.dig_choose_up_to(player, choose, Some(&amount))
    }

    fn dig_choose_up_to(&mut self, player: Players, choose: Choose, most: Option<&str>) -> String {
        let kind = Kind::Card(None);
        let one_at_most = choose.count == 1 && choose.up_to;
        if one_at_most {
            self.may = true;
        }
        let verb = match choose.to {
            PutTo::Hand { reveal: true } => ("reveal", "reveals"),
            PutTo::Exile => ("exile", "exiles"),
            PutTo::BattlefieldFaceDown(way) => way.verbs(),
            PutTo::Hand { reveal: false }
            | PutTo::Battlefield { .. }
            | PutTo::BattlefieldLandsTapped
            | PutTo::BattlefieldUnderYours { .. }
            | PutTo::CastFreeOrBottom
            | PutTo::BattlefieldOrHand { .. }
            | PutTo::BattlefieldOrHandIf { .. }
            | PutTo::BattlefieldWithCounter(_)
            | PutTo::LibraryBottom
            | PutTo::Graveyard => ("put", "puts"),
        };
        self.clause(player, verb, |c| {
            let cards = if choose.filter == Filter::Any {
                match (choose.count, choose.up_to) {
                    (u8::MAX, _) => "any number of them".to_owned(),
                    (1, _) => "one of them".to_owned(),
                    (n, true) => {
                        let most = most.map_or_else(|| number(n), str::to_owned);
                        format!("up to {most} of them")
                    }
                    (n, false) => format!("{} of them", number(n)),
                }
            } else {
                let noun = c.noun(choose.filter, kind);
                let cards = match (choose.count, choose.up_to) {
                    (u8::MAX, _) => format!("any number of {}", noun.any_of_them(kind)),
                    (1, _) => noun.indefinite(kind),
                    (n, true) => {
                        let most = most.map_or_else(|| number(n), str::to_owned);
                        format!("up to {most} {}", noun.plural(kind))
                    }
                    (n, false) => format!("{} {}", number(n), noun.plural(kind)),
                };
                let different = match choose.different {
                    Some(Quality::Name) => " with different names",
                    Some(Quality::Power) => " with different powers",
                    // The definition check refuses the others.
                    Some(_) | None => "",
                };
                format!("{cards}{different} from among them")
            };
            let them = if choose.count == 1 { "it" } else { "them" };
            match choose.to {
                PutTo::Hand { reveal: true } => {
                    let put = c.verb("put", "puts");
                    format!(
                        "{cards} and {put} {them} into {} hand",
                        c.possessive(player)
                    )
                }
                PutTo::BattlefieldFaceDown(way) if !way.enter_together() => cards,
                PutTo::Exile => cards,
                to @ (PutTo::Hand { reveal: false }
                | PutTo::Battlefield { .. }
                | PutTo::BattlefieldLandsTapped
                | PutTo::BattlefieldFaceDown(_)
                | PutTo::BattlefieldUnderYours { .. }
                | PutTo::CastFreeOrBottom
                | PutTo::BattlefieldOrHand { .. }
                | PutTo::BattlefieldOrHandIf { .. }
                | PutTo::BattlefieldWithCounter(_)
                | PutTo::LibraryBottom
                | PutTo::Graveyard) => format!("{cards} {}", c.put_to(player, to)),
            }
        })
    }

    /// "You may put one of them into your hand. Then put any number of land cards from among them
    /// onto the battlefield tapped and the rest into your graveyard."
    pub(in crate::render) fn dig_twice(
        &mut self,
        player: Players,
        looks: String,
        first: Choose,
        then: Choose,
        rest: LibraryRest,
        look: Amount,
    ) -> Vec<String> {
        // "You may put a creature card and/or a land card from among them into your hand."
        let one = |pick: Choose| {
            pick.count == 1 && pick.up_to && matches!(pick.to, PutTo::Hand { reveal: false })
        };
        if one(first) && one(then) {
            self.may = true;
            let takes = self.clause(player, ("put", "puts"), |c| {
                let card = Kind::Card(None);
                let [a, b] =
                    [first.filter, then.filter].map(|filter| c.noun(filter, card).indefinite(card));
                let library = c.possessive(player);
                format!("{a} and/or {b} from among them into {library} hand")
            });
            let rest = dig_rest_place(rest, &self.possessive(player));
            return vec![looks, takes, format!("put the rest {rest}")];
        }
        // Two exact picks of all the cards leave no rest: "Exile one of them and put the other
        // into your hand."
        if let (Amount::Fixed(2), Choose { count: 1, .. }, Choose { count: 1, .. }) =
            (look, first, then)
            && !first.up_to
            && !then.up_to
            && first.filter == Filter::Any
            && then.is_into_hand()
        {
            let first = self.dig_choose(player, first);
            let put = self.verb("put", "puts");
            let hand = self.put_to(player, then.to);
            return vec![looks, format!("{first} and {put} the other {hand}")];
        }
        // Three exact picks of all the cards: "Put one of them into your hand, put one of them on
        // the bottom of your library, and exile one of them."
        if then.to == PutTo::LibraryBottom && rest == LibraryRest::Exile {
            let first = self.dig_choose(player, first);
            let then = self.dig_choose(player, then);
            let exile = self.verb("exile", "exiles");
            return vec![looks, format!("{first}, {then}, and {exile} one of them")];
        }
        let first = self.dig_choose(player, first);
        let then = self.dig_choose(player, then);
        let rest = dig_rest_place(rest, &self.possessive(player));
        vec![looks, first, format!("then {then} and the rest {rest}")]
    }

    /// "You may put a land card from among them onto the battlefield tapped. If you don't, put a
    /// card from among them into your hand. Put the rest on the bottom of your library in a
    /// random order."
    pub(in crate::render) fn dig_else(
        &mut self,
        player: Players,
        looks: String,
        first: Choose,
        otherwise: Choose,
        rest: LibraryRest,
    ) -> Vec<String> {
        let first = self.dig_choose(player, first);
        let otherwise = if otherwise.is_into_hand() && otherwise.count == 1 {
            format!(
                "put a card from among them into {} hand",
                self.possessive(player)
            )
        } else {
            self.dig_choose(player, otherwise)
        };
        let rest = dig_rest_place(rest, &self.possessive(player));
        vec![
            looks,
            first,
            format!("if you don't, {otherwise}"),
            format!("put the rest {rest}"),
        ]
    }

    /// "Look at the top three cards of your library, then put them back in any order."
    pub(in crate::render) fn look_and_put_back(
        &mut self,
        player: Players,
        look: Amount,
    ) -> Vec<String> {
        vec![self.clause(player, ("look", "looks"), |c| {
            let put = c.verb("put", "puts");
            format!(
                "at {}, then {put} them back in any order",
                c.top_cards(player, look)
            )
        })]
    }

    /// Where [`PutTo`] puts a card, after the verb "put": "into your hand", "onto the
    /// battlefield tapped", "into your graveyard", "into exile".
    pub(in crate::render) fn put_to(&mut self, player: Players, to: PutTo) -> String {
        match to {
            PutTo::Hand { .. } => format!("into {} hand", self.possessive(player)),
            PutTo::Battlefield { tapped: false } => "onto the battlefield".to_owned(),
            PutTo::Battlefield { tapped: true } => "onto the battlefield tapped".to_owned(),
            // A look words the two moves itself (`dig_lands_tapped`).
            PutTo::BattlefieldLandsTapped => "onto the battlefield, lands tapped".to_owned(),
            PutTo::BattlefieldUnderYours { tapped: false } => {
                "onto the battlefield under your control".to_owned()
            }
            PutTo::BattlefieldUnderYours { tapped: true } => {
                "onto the battlefield tapped under your control".to_owned()
            }
            PutTo::BattlefieldFaceDown(_) => "onto the battlefield face down".to_owned(),
            PutTo::BattlefieldWithCounter(kind) => {
                let name = kind.name();
                let a = if name.starts_with(['a', 'e', 'i', 'o', 'u']) {
                    "an"
                } else {
                    "a"
                };
                format!("onto the battlefield with {a} {name} counter on it")
            }
            PutTo::Graveyard => format!("into {} graveyard", self.possessive(player)),
            PutTo::Exile => "into exile".to_owned(),
            // A reveal-until words the cast itself (`reveal_until_then`).
            PutTo::CastFreeOrBottom => {
                format!("onto the bottom of {} library", self.possessive(player))
            }
            PutTo::LibraryBottom => {
                format!("on the bottom of {} library", self.possessive(player))
            }
            // A look words both places itself (`dig_battlefield_or_hand`).
            PutTo::BattlefieldOrHand { .. } | PutTo::BattlefieldOrHandIf { .. } => format!(
                "onto the battlefield or into {} hand",
                self.possessive(player)
            ),
        }
    }

    /// "Reveal cards from the top of your library until you reveal a basic land card. Put that
    /// card into your hand and all other cards revealed this way into your graveyard."
    pub(in crate::render) fn reveal_until_then(
        &mut self,
        player: Players,
        filter: Filter,
        then: Revealed,
        amount: Option<Amount>,
    ) -> Vec<String> {
        let reveal = self.reveal_until_counted(player, filter, then.matches, amount);
        if then.found == PutTo::CastFreeOrBottom {
            let library = self.possessive(player);
            let rest = dig_rest_place(then.rest, &library);
            return vec![
                reveal,
                "you may cast that card without paying its mana cost".to_owned(),
                format!("put all revealed cards not cast this way {rest}"),
            ];
        }
        // "Put that card onto the battlefield tapped under your control and the rest into their
        // graveyard": you put it, and the rest stay the revealing player's.
        if let PutTo::BattlefieldUnderYours { .. } = then.found {
            let found = self.put_to(Players::You, then.found);
            let library = if player == Players::You {
                "your"
            } else {
                "their"
            };
            let rest = match then.rest {
                LibraryRest::Graveyard => format!("into {library} graveyard"),
                rest => dig_rest_place(rest, library),
            };
            let put = format!("put that card {found} and the rest {rest}");
            return vec![reveal, put];
        }
        let put = self.clause(player, ("put", "puts"), |c| {
            let found = c.put_to(player, then.found);
            let library = c.possessive(player);
            let rest = match then.rest {
                LibraryRest::Graveyard => {
                    format!("all other cards revealed this way into {library} graveyard")
                }
                rest @ (LibraryRest::Bottom(_)
                | LibraryRest::Top
                | LibraryRest::Exile
                | LibraryRest::Hand
                | LibraryRest::Shuffled) => {
                    format!("the rest {}", dig_rest_place(rest, &library))
                }
            };
            let that = if then.matches > 1 || amount.is_some() {
                let kind = Kind::Card(None);
                format!("those {}", c.noun(filter, kind).plural(kind))
            } else {
                "that card".to_owned()
            };
            format!("{that} {found} and {rest}")
        });
        vec![reveal, put]
    }

    /// A search's split between two places: "put one onto the battlefield tapped and the
    /// other into your hand", or "the others" when more than one may be left, with
    /// "reveal those cards" first when either destination reveals.
    pub(in crate::render) fn found_split(
        &mut self,
        player: Players,
        to: Found,
        put: &str,
        found: Amount,
    ) -> String {
        let (count, first, rest) = if let Found::Split { first, rest } = to {
            (1, first, rest)
        } else if let Found::SplitMany { count, first, rest } = to {
            (count, first, rest)
        } else {
            unreachable!("only a split search has two places by choice")
        };
        let reveal = matches!(
            (first, rest),
            (PutTo::Hand { reveal: true }, _) | (_, PutTo::Hand { reveal: true })
        );
        let first_text = self.put_to(player, first);
        let rest_text = self.put_to(player, rest);
        let one_left = matches!(found, Amount::Fixed(n) if n.checked_sub(count) == Some(1));
        let other = if one_left { "the other" } else { "the others" };
        let some = match count {
            1 => "one".to_owned(),
            _ => format!("{} of them", number(count)),
        };
        let split = format!("{put} {some} {first_text} and {other} {rest_text}");
        if reveal {
            let reveal_verb = if self.may {
                "reveal"
            } else {
                self.verb("reveal", "reveals")
            };
            format!("{reveal_verb} those cards, {split}")
        } else {
            split
        }
    }

    /// With a named controller, Oracle says "put ... onto the battlefield" for cards gathered
    /// from all graveyards or for a target card exiled with the source.
    fn puts_from_exile_or_all_graveyards(&self, onto: &PutOnto) -> bool {
        onto.under.is_some()
            && match onto.objects {
                Objects::All {
                    zone: crate::Zone::Graveyard,
                    ..
                } => true,
                Objects::Target(spec) => self.targets.get(spec.index()).is_some_and(|target| {
                    target.with_this && target.kind == crate::TargetKind::ExiledCard
                }),
                _ => false,
            }
    }

    /// The card a "reveal the top card of your library. If it's ..., you may put it onto the
    /// battlefield" ability puts there: what its first two instructions say and nothing else,
    /// so that "it" is the one card revealed.
    pub(in crate::render) fn put_of_revealed_top(&self) -> Option<&'static PutOnto> {
        let crate::Behavior::Data(&crate::Effect::Sequence(effects)) = self.ability?.body() else {
            return None;
        };
        let [
            crate::Effect::Reveal(Objects::LibraryTop {
                players: &Players::You,
                count: &crate::Amount::Fixed(1),
            }),
            crate::Effect::If {
                condition: crate::Condition::Is(Objects::Those, _),
                then:
                    &crate::Effect::May {
                        effect: &crate::Effect::PutOntoBattlefield(put),
                        ..
                    },
                otherwise: None,
            },
            ..,
        ] = *effects
        else {
            return None;
        };
        (put.objects == Objects::Those
            && put.under.is_none()
            && !put.linked
            && put.changed.is_empty()
            && put.attacking_if.is_none()
            && put.counters_if.is_none())
        .then_some(put)
    }

    /// "Return this card from your graveyard to the battlefield tapped with a finality counter on
    /// it", "put this card from your hand onto the battlefield": an ability that works in the
    /// zone its card is in, and puts the card itself onto the battlefield.
    fn put_itself_onto(&mut self, onto: &PutOnto, tapped: &str) -> Option<String> {
        if let Some(said) = self.returns_as_aura(onto) {
            return Some(said);
        }
        // "If this card is exiled, put it onto the battlefield attacking": a triggered ability
        // that works only in exile, which says where the card must be.
        if onto.objects == Objects::This
            && onto.attacking == Some(Attacking::Players(Defenders::EachOpponent))
            && matches!(onto.under, None | Some(Players::You))
            && onto.changed.is_empty()
            && onto.attacking_if.is_none()
            && !onto.linked
            && self
                .ability
                .is_some_and(|a| a.zones() == ZoneSet::EXILE && a.trigger().is_some())
        {
            let counters = self.with_counters(onto, false);
            return Some(format!(
                "if this card is exiled, put it onto the battlefield{tapped}{counters}"
            ));
        }
        if onto.objects != Objects::This || onto.under.is_some() {
            return None;
        }
        let counters = self.with_counters(onto, false);
        let from = match self.ability?.zones() {
            ZoneSet::GRAVEYARD => "your graveyard",
            zones if zones == ZoneSet::GRAVEYARD.union(ZoneSet::EXILE) => {
                "your graveyard or from exile"
            }
            // Ninjutsu puts the destination first (CR 702.49a).
            ZoneSet::HAND if onto.attacking.is_some() => {
                return Some(format!(
                    "put this card onto the battlefield from your hand{tapped}{counters}"
                ));
            }
            ZoneSet::HAND => {
                return Some(format!(
                    "put this card from your hand onto the battlefield{tapped}{counters}"
                ));
            }
            _ => return None,
        };
        Some(format!(
            "return this card from {from} to the battlefield{tapped}{counters}"
        ))
    }

    /// "Return target Aura or Equipment card from your graveyard to the battlefield attached to
    /// a creature you control" ([`crate::Effect::PutOntoAttached`]).
    pub(in crate::render) fn put_onto_attached(&mut self, put: &PutOnto, host: &Filter) -> String {
        let text = self.put_onto(put);
        // A host that can only be this permanent is named: "attached to this creature".
        let host = match *host {
            Filter::OneOf(&Objects::This) => self.objects(Objects::This),
            _ => self
                .noun(*host, Kind::Permanent)
                .indefinite(Kind::Permanent),
        };
        format!("{text} attached to {host}")
    }

    /// "Put each creature card exiled with this artifact onto the battlefield under your control
    /// with a flying counter on it": the cards of `onto`, each named alone.
    fn each_exiled(&mut self, onto: &PutOnto) -> Option<String> {
        let Objects::Matching(&Objects::ExiledWithThis, filter) = onto.objects else {
            return None;
        };
        onto.under?;
        let kind = Kind::of_matching(Objects::ExiledWithThis);
        let noun = self.noun(filter, kind).singular(kind);
        Some(format!("each {noun} exiled with {}", self.this))
    }

    /// Whether this ability chooses at random among the cards that a search of the face
    /// exiled with this object.
    fn chooses_searched_exile_at_random(&self) -> bool {
        let chooses = |instruction: &Effect| {
            matches!(instruction, Effect::ChooseAtRandom(Objects::ExiledWithThis))
        };
        self.searches_into_exile()
            && self.ability.is_some_and(|ability| {
                matches!(ability.body(), crate::Behavior::Data(effect) if effect.any(&chooses))
            })
    }

    /// `what`, the target card `objects` put onto the battlefield under a player's control,
    /// with whose graveyard it comes from.
    fn say_whose_graveyard(&self, objects: Objects, what: &str) -> String {
        if let Objects::Target(spec) = objects
            && (self.targets.get(spec.index()))
                .is_some_and(|target| target.filter.reads_defending_player())
        {
            // The filter names the graveyard's owner.
            let what = what
                .replacen(" in defending player's graveyard", "", 1)
                .replacen(" they own", "", 1)
                .replacen(" from a graveyard", "", 1);
            format!("{what} from defending player's graveyard")
        } else if unmarked(what).ends_with(" graveyard") {
            what.replacen(" in ", " from ", 1)
        } else {
            format!("{what} from a graveyard")
        }
    }

    /// "Return enchanted creature card to the battlefield under your control", for a
    /// [`PutOnto`]. A card "returns" to the battlefield from a graveyard or from exile.
    pub(in crate::render) fn put_onto(&mut self, onto: &PutOnto) -> String {
        let tapped = match (onto.tapped, onto.attacking.is_some()) {
            (true, true) => " tapped and attacking",
            (true, false) => " tapped",
            (false, true) => " attacking",
            (false, false) => "",
        };
        if let Some(said) = (self.puts_what_was_put_there(onto))
            .or_else(|| self.return_each_from_your_graveyard(onto, tapped))
            .or_else(|| self.put_itself_onto(onto, tapped))
            .or_else(|| self.return_all_exiled_but_this(onto, tapped))
        {
            return said;
        }
        // "Put them onto the battlefield": every card of a "one or more" graveyard trigger.
        let batch = onto.objects == Objects::TriggeredOn
            && self
                .ability
                .and_then(|a| a.trigger())
                .is_some_and(|trigger| trigger.batched && super::graveyard_arrival(trigger.event));
        if batch && onto.under.is_none() {
            self.plural = true;
            return format!("put them onto the battlefield{tapped}");
        }
        // "You may put the exiled card onto the battlefield": the card a search exiled.
        if onto.objects == Objects::ExiledWithThis
            && onto.under.is_none()
            && self.searches_into_exile()
        {
            return self.clause(Players::You, ("put", "puts"), |_| {
                format!("the exiled card onto the battlefield{tapped}")
            });
        }
        // "You may put it onto the battlefield": a card revealed from the top of a library was
        // never on the battlefield.
        if self.put_of_revealed_top() == Some(onto) {
            let counters = self.with_counters(onto, false);
            return self.clause(Players::You, ("put", "puts"), |_| {
                format!("it onto the battlefield{tapped}{counters}")
            });
        }
        // "Choose a card at random exiled with this enchantment and put it onto the
        // battlefield tapped": a card a search exiled was never on the battlefield, so it is
        // put there, not returned, and it is yours already.
        if onto.objects == Objects::Those
            && matches!(onto.under, None | Some(Players::You))
            && self.chooses_searched_exile_at_random()
        {
            let counters = self.with_counters(onto, false);
            return self.clause(Players::You, ("put", "puts"), |_| {
                format!("it onto the battlefield{tapped}{counters}")
            });
        }
        // "Return this card and target land card from your graveyard to the battlefield": both
        // are cards of one graveyard, said once.
        if let Objects::And(this, other) = onto.objects
            && *this == Objects::This
            && onto.under.is_none()
            && self
                .ability
                .is_some_and(|a| a.zones() == ZoneSet::GRAVEYARD)
        {
            let other = self.moved_card(*other);
            let other = other.strip_suffix(" in your graveyard").unwrap_or(&other);
            return format!(
                "return this card and {other} from your graveyard to the battlefield{tapped}"
            );
        }
        let each_exiled = self.each_exiled(onto);
        let plural = self.is_plural(onto.objects);
        let control = match onto.under {
            None => owners(plural, "control"),
            Some(Players::EachOpponent) => "an opponent's control".to_owned(),
            Some(Players::You) => "your control".to_owned(),
            Some(player) => format!("{} control", possessive(&self.player(player))),
        };
        let mut what =
            self.moved_card(onto.objects)
                .replacen(" in all graveyards", " from all graveyards", 1);
        let from_graveyard = matches!(onto.objects, Objects::Target(spec) if
            self.targets.get(spec.index()).is_some_and(|target|
                target.kind == crate::TargetKind::GraveyardCard));
        let (verbs, destination) = if from_graveyard && onto.under.is_some() {
            what = self.say_whose_graveyard(onto.objects, &what);
            (("put", "puts"), "onto")
        } else if let Some(each) = &each_exiled {
            what.clone_from(each);
            (("put", "puts"), "onto")
        } else if self.puts_from_exile_or_all_graveyards(onto) {
            (("put", "puts"), "onto")
        } else {
            (("return", "returns"), "to")
        };
        // A card in your graveyard is yours, so Oracle text leaves out under whose control it
        // returns.
        let yours = from_graveyard && onto.under.is_none() && what.contains(" in your graveyard");
        if yours {
            // "Target creature card with mana value 3 or less from your graveyard": the zone
            // follows everything said of the card.
            what = what.replacen(" in your graveyard", "", 1) + " from your graveyard";
        }
        let counters = self.with_counters(onto, plural && each_exiled.is_none());
        // "Onto the battlefield under your control tapped and attacking" names the control
        // first.
        let rest = if from_graveyard && onto.attacking.is_some() && onto.under.is_some() {
            format!(" {destination} the battlefield under {control}{tapped}{counters}")
        } else if yours {
            format!(" {destination} the battlefield{tapped}{counters}")
        } else {
            format!(" {destination} the battlefield{tapped} under {control}{counters}")
        };
        self.discarded = None;
        self.those_named = None;
        let clause = self.clause(Players::You, verbs, |_| format!("{what}{rest}"));
        self.plural = plural;
        match self.changed_as_entering(onto.changed, plural) {
            Some(changed) => format!("{clause}. {}", capitalized(&changed)),
            None => clause,
        }
    }
}

impl Ctx {
    /// " with a hexproof counter and an indestructible counter on it", or nothing.
    pub(super) fn with_counters(&mut self, onto: &PutOnto, plural: bool) -> String {
        if onto.counters.is_empty() {
            return String::new();
        }
        let on = if plural { "each of them" } else { "it" };
        let only = onto.counters_if.map_or_else(String::new, |types| {
            let noun = self.noun(Filter::Types(types), Kind::Permanent);
            format!(" if it's {}", noun.indefinite(Kind::Permanent))
        });
        format!(
            " with {} on {on}{only}",
            self.arrival_counters(onto.counters)
        )
    }

    /// "They are 5/5 Elemental creatures in addition to their other types", "it's a 1/1 Spirit
    /// creature with flying in addition to its other types": a card that enters as a creature of
    /// a fixed size as well. None for any other change.
    fn creature_as_entering(&self, changed: &[Modification], plural: bool) -> Option<String> {
        let [
            Modification::AddTypes(Types::CREATURE),
            Modification::AddSubtypeWord(word),
            keywords_added @ ..,
            Modification::SetBasePt(Amount::Fixed(power), Amount::Fixed(toughness)),
        ] = changed
        else {
            return None;
        };
        let with = match keywords_added {
            [] => String::new(),
            [Modification::AddKeywords(set)] => format!(" with {}", list(&keywords(*set), "and")),
            _ => return None,
        };
        let word = word.read(&self.words).name();
        Some(if plural {
            format!(
                "they are {power}/{toughness} {word} creatures{with} in addition to their other \
                 types"
            )
        } else {
            format!(
                "it's a {power}/{toughness} {word} creature{with} in addition to its other types"
            )
        })
    }

    /// "It's a Skeleton in addition to its other types and has no abilities", what a permanent put
    /// onto the battlefield enters changed to.
    pub(super) fn changed_as_entering(
        &mut self,
        changed: &[Modification],
        plural: bool,
    ) -> Option<String> {
        // "It's a Treasure artifact with "...," and it loses all other card types", since a set
        // card type replaces the old ones (see CR 205.1a).
        if let [
            Modification::SetTypes(set),
            Modification::SetSubtypeWord(word),
            Modification::Grant(ix),
        ] = changed
            && !plural
        {
            let kind = types(*set).join(" ");
            let kind = with_article(&format!("{} {kind}", word.read(&self.words).name()));
            // A comma stands in place of the quoted sentence's period, inside the quotation.
            let granted = self.granted(*ix).replace(".\"", ",\"");
            return Some(format!(
                "it's {kind} with {granted} and it loses all other card types"
            ));
        }
        // Only the first part names the permanent: "it has flying and is an Angel in addition
        // to its other types".
        let mut parts: Vec<String> = Vec::new();
        if let Some(creature) = self.creature_as_entering(changed, plural) {
            return Some(creature);
        }
        // "Each of them is a 1/1 Spirit in addition to its other types."
        if let [
            Modification::SetBasePt(Amount::Fixed(power), Amount::Fixed(toughness)),
            Modification::AddSubtypeWord(word),
        ] = changed
        {
            let who = if plural { "each of them is" } else { "it's" };
            let word = word.read(&self.words).name();
            return Some(format!(
                "{who} a {power}/{toughness} {word} in addition to its other types"
            ));
        }
        for &modification in changed {
            let first = parts.is_empty();
            if let Modification::AddSubtypeWord(word) = modification {
                let word = word.read(&self.words).name();
                parts.push(match (first, plural) {
                    (true, true) => format!("they're {word}s in addition to their other types"),
                    (true, false) => {
                        format!("it's {} in addition to its other types", with_article(word))
                    }
                    (false, true) => format!("are {word}s in addition to their other types"),
                    (false, false) => {
                        format!("is {} in addition to its other types", with_article(word))
                    }
                });
            } else if let Modification::AddKeywords(set) = modification {
                let (who, has) = if plural {
                    ("they ", "have")
                } else {
                    ("it ", "has")
                };
                let who = if first { who } else { "" };
                parts.push(format!("{who}{has} {}", list(&keywords(set), "and")));
            } else if matches!(modification, Modification::LoseAllAbilities) {
                let has = if plural { "have" } else { "has" };
                parts.push(format!("{has} no abilities"));
            } else if let Modification::AddTypes(set) = modification {
                let types = a_types(set);
                parts.push(if plural {
                    format!("they're each {types} in addition to their other types")
                } else {
                    format!("it's {types} in addition to its other types")
                });
            } else if let Modification::SetTypes(set) = modification {
                // "It's an enchantment." The other card types go (see CR 205.1a).
                let types = a_types(set);
                parts.push(match (first, plural) {
                    (true, true) => format!("each of them is {types}"),
                    (true, false) => format!("it's {types}"),
                    (false, true) => format!("are each {types}"),
                    (false, false) => format!("is {types}"),
                });
            } else if let Modification::SetBasePt(Amount::Fixed(p), Amount::Fixed(t)) = modification
            {
                let has = if plural { "have" } else { "has" };
                let who = match (first, plural) {
                    (false, _) => "",
                    (true, true) => "they ",
                    (true, false) => "it ",
                };
                parts.push(format!("{who}{has} base power and toughness {p}/{t}"));
            }
        }
        (!parts.is_empty()).then(|| parts.join(" and "))
    }
}

/// Where the one card left over from a dig goes: as [`dig_rest_place`], without an order for
/// the bottom of the library.
pub(super) fn other_place(rest: LibraryRest, library: &str) -> String {
    match rest {
        LibraryRest::Bottom(_) => format!("on the bottom of {library} library"),
        LibraryRest::Top => format!("on top of {library} library"),
        LibraryRest::Graveyard | LibraryRest::Exile | LibraryRest::Hand | LibraryRest::Shuffled => {
            dig_rest_place(rest, library)
        }
    }
}

/// The cards left over from a dig and where they go, after "and": "the rest on the bottom
/// of your library in a random order", or "exile the rest".
pub(super) fn dig_rest(c: &Ctx, rest: LibraryRest, library: &str) -> String {
    if rest == LibraryRest::Exile {
        format!("{} the rest", c.verb("exile", "exiles"))
    } else {
        format!("the rest {}", dig_rest_place(rest, library))
    }
}
