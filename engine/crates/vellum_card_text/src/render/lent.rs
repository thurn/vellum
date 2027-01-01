//! The abilities an effect gives that no quotation spells out: those of other cards, and
//! flashback.

use super::Ctx;
use super::filters::{Kind, Noun};
use crate::continuous::FlashbackCost;
use crate::{Filter, Objects, Zone};

/// "You may spend blue mana as though it were mana of any color to activate those abilities"
/// ([`crate::Lends::spending`]).
fn spending_text(spending: crate::LentSpending) -> String {
    let mana = match spending {
        crate::LentSpending::AnyMana => "mana".to_owned(),
        crate::LentSpending::Mana(color) => format!("{} mana", crate::naming::mana_color(color)),
    };
    format!("You may spend {mana} as though it were mana of any color to activate those abilities")
}

/// `text`, which says what permanents gain, with their duration before the sentence about the mana
/// that activates those abilities: "gains all activated abilities of target artifact until end of
/// turn. You may spend blue mana ..." `None` for a `text` with no such sentence.
pub(super) fn spending_after_duration(
    text: &str,
    modifications: &[crate::Modification],
    with_duration: impl Fn(&str) -> String,
) -> Option<String> {
    let [crate::Modification::Lend(lent)] = modifications else {
        return None;
    };
    let sentence = format!(". {}", spending_text(lent.which.spending()?));
    let gains = text.strip_suffix(&sentence)?;
    Some(format!("{}{sentence}", with_duration(gains)))
}

impl Ctx {
    /// "Has beam me up. The beam me up cost is equal to that spell's mana cost. Scotty can't be
    /// beamed up to cast a spell this way." ([`crate::Modification::GrantBeamMeUp`]), where `has` is
    /// the verb.
    pub(super) fn beam_me_up(&self, has: &str, exclude_source: bool) -> String {
        let given =
            format!("{has} beam me up. The beam me up cost is equal to that spell's mana cost");
        if exclude_source {
            let this = super::words::capitalized(&self.this);
            format!("{given}. {this} can't be beamed up to cast a spell this way")
        } else {
            given
        }
    }

    /// "All activated abilities of all creature cards exiled with this artifact" or "all
    /// activated abilities of all creature cards in all graveyards" ([`crate::Modification::Lend`]).
    pub(super) fn lent(&mut self, lent: &crate::Lent) -> String {
        // "Each activated ability of the exiled cards used to craft it. You may activate each of
        // those abilities only once each turn."
        if lent.which.once_each_turn() {
            let abilities = match lent.from {
                crate::LentFrom::ExiledWithThis(Filter::Any) => {
                    format!("each activated ability of {}", self.exiled_with_this("it"))
                }
                crate::LentFrom::ExiledWithThis(_)
                | crate::LentFrom::Graveyards(_)
                | crate::LentFrom::Exile(_)
                | crate::LentFrom::Battlefield(_)
                | crate::LentFrom::ChosenPermanent
                | crate::LentFrom::LibraryTop(_)
                | crate::LentFrom::DelvePayment
                | crate::LentFrom::RemovedFromDraft(_)
                | crate::LentFrom::Carried
                | crate::LentFrom::Target(_)
                | crate::LentFrom::LastChosen => self.lent(&crate::Lent {
                    which: crate::Lends::Activated,
                    ..*lent
                }),
            };
            return format!(
                "{abilities}. You may activate each of those abilities only once each turn"
            );
        }
        let which = match lent.which {
            crate::Lends::Activated
            | crate::Lends::ActivatedNonMana
            | crate::Lends::ActivatedOnceEachTurn
            | crate::Lends::NonloyaltyAnyColor
            | crate::Lends::ActivatedColorAsAny(_)
            | crate::Lends::ActivatedAnyColor => "all activated abilities",
            crate::Lends::ActivatedAndTriggered => "all activated and triggered abilities",
            crate::Lends::Triggered => "all triggered abilities",
            crate::Lends::Loyalty => "all loyalty abilities",
        };
        let kind = Kind::Card(None);
        let from = match lent.from {
            // "The exiled card", where one at most is exiled with it, as Idris says.
            crate::LentFrom::ExiledWithThis(Filter::Any) if self.exiles_one_card() => {
                format!("{which} of the exiled card")
            }
            crate::LentFrom::ExiledWithThis(filter) => {
                let cards = self.noun(filter, kind).plural(kind);
                format!("{which} of all {cards} exiled with {}", self.this)
            }
            crate::LentFrom::Graveyards(filter) => self.in_graveyards(which, filter),
            crate::LentFrom::Exile(filter) => {
                let cards = self.noun(filter, kind).plural(kind);
                if let Some((head, tail)) = cards.split_once(" with ") {
                    format!("{which} of all {head} in exile with {tail}")
                } else {
                    format!("{which} of all {cards} in exile")
                }
            }
            // "Creatures you control that don't have the same name as this creature."
            crate::LentFrom::Battlefield(filter) => {
                let permanents = self.permanents_but_its_namesakes(filter);
                if lent.which == crate::Lends::Loyalty {
                    format!("{which} of all other {permanents} on the battlefield")
                } else if matches!(filter, Filter::Types(_)) {
                    // "All activated abilities of all lands on the battlefield": nobody's alone.
                    format!("{which} of all {permanents} on the battlefield")
                } else {
                    let all = if self.says_each() { "all " } else { "" };
                    format!("{which} of {all}{permanents}")
                }
            }
            crate::LentFrom::ChosenPermanent => format!("{which} of {}", self.chosen_permanent()),
            crate::LentFrom::LastChosen => format!("{which} of the last chosen card"),
            crate::LentFrom::Carried => format!("{which} of that card"),
            crate::LentFrom::Target(spec) => {
                format!("{which} of {}", self.objects(Objects::Target(spec)))
            }
            crate::LentFrom::RemovedFromDraft(card) => {
                format!("{which} of {}", Self::removed_from_draft(card))
            }
            crate::LentFrom::DelvePayment => format!(
                "{which} of all creature cards exiled with {}'s delve ability",
                self.this
            ),
            crate::LentFrom::LibraryTop(filter) => {
                let card = self.noun(filter, kind).singular(kind);
                format!(
                    "{which} of the top card of your library as long as it is {}",
                    super::words::with_article(&card)
                )
            }
        };
        let from = if lent.which == crate::Lends::NonloyaltyAnyColor {
            format!("{from} except for loyalty abilities")
        } else {
            from
        };
        if let Some(spending) = lent.which.spending() {
            format!("{from}. {}", spending_text(spending))
        } else if lent.which.mana()
            || !lent.which.activated()
            || lent.which == crate::Lends::Loyalty
        {
            from
        } else {
            format!("{from} except mana abilities")
        }
    }

    /// `which` abilities of the cards in graveyards that `filter` accepts.
    fn in_graveyards(&mut self, which: &str, filter: Filter) -> String {
        // A graveyard holds only its owner's cards: "all artifact cards in your graveyard".
        let (filter, whose) = match filter {
            Filter::All(&[filter, Filter::Owned(&crate::effect::Players::You)]) => {
                (filter, "your graveyard")
            }
            filter => (filter, "all graveyards"),
        };
        let kind = Kind::Card(None);
        let cards = self.noun(filter, kind).plural(kind);
        format!("{which} of all {cards} in {whose}")
    }

    /// "Flying as long as a card exiled with it has flying. The same is true for ..."
    /// ([`crate::Modification::BorrowKeywords`]).
    pub(super) fn borrowed_keywords(
        &mut self,
        set: crate::Keywords,
        from: &crate::LentFrom,
    ) -> String {
        let names = borrowed_names(set, false);
        let Some((first, rest)) = names.split_first() else {
            return String::new();
        };
        let source = self.borrowed_source(from, "it");
        if rest.is_empty() {
            format!("{first} as long as {source} has {first}")
        } else {
            format!(
                "{first} as long as {source} has {first}. The same is true for {}",
                super::words::list(rest, "and")
            )
        }
    }
}

impl Ctx {
    /// "As long as the top card of your library is a Goblin card, this creature has all activated
    /// abilities of that card" ([`crate::LentFrom::LibraryTop`]).
    pub(super) fn lent_by_library_top(&mut self, layer: &crate::LayerSpec) -> Option<String> {
        let [
            crate::Modification::Lend(crate::Lent {
                from: crate::LentFrom::LibraryTop(filter),
                which: crate::Lends::Activated,
            }),
        ] = layer.modifications
        else {
            return None;
        };
        if layer.condition.is_some() {
            return None;
        }
        let kind = Kind::Card(None);
        let card = self.noun(*filter, kind).singular(kind);
        let has = if self.is_plural(layer.affected) {
            "have"
        } else {
            "has"
        };
        let who = self.modified_objects(layer.affected);
        Some(format!(
            "as long as the top card of your library is {}, {who} {has} all activated abilities of that card",
            super::words::with_article(&card)
        ))
    }

    /// "Protection as long as a card exiled with it has protection"
    /// ([`crate::Modification::BorrowProtection`]).
    pub(super) fn borrowed_protection(&mut self, from: &crate::LentFrom) -> String {
        let source = self.borrowed_source(from, "it");
        format!("protection as long as {source} has protection")
    }

    /// "As long as a card exiled with Eater of Virtue has flying, equipped creature has flying. The
    /// same is true for ... menace, protection, reach ...": keywords and protections borrowed from
    /// the same cards, said as one list.
    pub(super) fn keywords_and_protection_borrowed(
        &mut self,
        layer: &crate::LayerSpec,
    ) -> Option<String> {
        let [
            crate::Modification::BorrowKeywords { keywords, from },
            crate::Modification::BorrowProtection(protection_from),
        ] = layer.modifications
        else {
            return None;
        };
        if from != protection_from || layer.condition.is_some() {
            return None;
        }
        let names = borrowed_names(*keywords, true);
        let (first, rest) = names.split_first()?;
        let this = self.this.clone();
        let source = self.borrowed_source(from, &this);
        let has = if self.is_plural(layer.affected) {
            "have"
        } else {
            "has"
        };
        let who = self.modified_objects(layer.affected);
        // "This creature has flying as long as an exiled card used to craft it has flying."
        if self.crafted {
            let source = self.borrowed_source(from, "it");
            return Some(format!(
                "{who} {has} {first} as long as {source} has {first}. The same is true for {}",
                super::words::list(rest, "and")
            ));
        }
        Some(format!(
            "as long as {source} has {first}, {who} {has} {first}. The same is true for {}",
            super::words::list(rest, "and")
        ))
    }

    /// "Protection from any color that [a permanent] has protection from"
    /// ([`crate::Modification::BorrowColorProtection`]), where nothing says it beside keywords.
    pub(super) fn borrowed_color_protection(&mut self, from: &crate::LentFrom) -> String {
        let source = self.borrowed_source(from, "it");
        format!("protection from any color that {source} has protection from")
    }

    /// "As long as an opponent controls a creature with flying not named Escaped Shapeshifter, this
    /// creature has flying. The same is true for first strike, trample, and protection from any
    /// color": keywords and protection from colors borrowed from the permanents that opponents
    /// control.
    pub(super) fn borrowed_from_opponents(&mut self, layer: &crate::LayerSpec) -> Option<String> {
        const THEIRS: Filter = Filter::Whose(&crate::Players::EachOpponent);
        let [
            crate::Modification::BorrowKeywords {
                keywords,
                from: from @ crate::LentFrom::Battlefield(Filter::All(parts)),
            },
            crate::Modification::BorrowColorProtection(protection_from),
        ] = layer.modifications
        else {
            return None;
        };
        if from != protection_from || layer.condition.is_some() || !parts.contains(&THEIRS) {
            return None;
        }
        let mut listed = borrowed_names(*keywords, false);
        listed.push("protection from any color".to_owned());
        let (first, rest) = listed.split_first()?;
        let kind = Kind::of_zone(Zone::Battlefield);
        // "A creature with flying not named Escaped Shapeshifter."
        let (namesakes, others): (Vec<Filter>, Vec<Filter>) = (parts.iter())
            .filter(|&&part| part != THEIRS)
            .partition(|part| matches!(part, Filter::Not(Filter::Named(_))));
        let mut noun = Noun::default();
        for part in others {
            self.add(&mut noun, part, kind);
        }
        noun.suffix(format!("with {first}"));
        for part in namesakes {
            self.add(&mut noun, part, kind);
        }
        let lender = noun.indefinite(kind);
        let has = if self.is_plural(layer.affected) {
            "have"
        } else {
            "has"
        };
        let who = self.modified_objects(layer.affected);
        Some(format!(
            "as long as an opponent controls {lender}, {who} {has} {first}. The same is true for {}",
            super::words::list(rest, "and")
        ))
    }

    /// "Creatures you control gain flying until end of turn if a creature you control has flying. The
    /// same is true for ... landwalk, protection ...": what a resolving effect borrows from the
    /// permanents a filter accepts, or "... if a creature card in your graveyard has flying" from
    /// your graveyard.
    pub(super) fn borrowed_at_once(
        &mut self,
        objects: Objects,
        modifications: &[crate::Modification],
        duration: crate::Duration,
    ) -> Option<String> {
        let [
            crate::Modification::BorrowKeywords { keywords, from },
            protection @ ..,
        ] = modifications
        else {
            return None;
        };
        let (zone, filter) = match **from {
            crate::LentFrom::Battlefield(filter) => (Zone::Battlefield, filter),
            crate::LentFrom::Graveyards(Filter::All(
                &[kind, Filter::Whose(&crate::Players::You)],
            )) if protection.is_empty() => (Zone::Graveyard, kind),
            _ => return None,
        };
        let protection = match protection {
            [] => false,
            [crate::Modification::BorrowProtection(crate::LentFrom::Battlefield(from))]
                if *from == filter =>
            {
                true
            }
            _ => return None,
        };
        let names = borrowed_names(*keywords, protection);
        let (first, rest) = names.split_first()?;
        let gain = if self.is_plural(objects) {
            "gain"
        } else {
            "gains"
        };
        let who = self.modified_objects(objects);
        let what = Kind::of_zone(zone);
        let mut lender = self.noun(filter, what).indefinite(what);
        if zone == Zone::Graveyard {
            lender.push_str(" in your graveyard");
        }
        let lasts = super::words::duration_suffix(duration, &self.this);
        let said = format!("{who} {gain} {first}{lasts} if {lender} has {first}");
        Some(if rest.is_empty() {
            said
        } else {
            format!(
                "{said}. The same is true for {}",
                super::words::list(rest, "and")
            )
        })
    }

    /// "If a creature card with flying was exiled with this creature's delve ability, this creature
    /// has flying. The same is true for ..." ([`crate::LentFrom::DelvePayment`]).
    pub(super) fn keywords_delved(&mut self, layer: &crate::LayerSpec) -> Option<String> {
        let [
            crate::Modification::BorrowKeywords {
                keywords,
                from: crate::LentFrom::DelvePayment,
            },
        ] = layer.modifications
        else {
            return None;
        };
        if layer.condition.is_some() {
            return None;
        }
        self.has_each_of(layer.affected, *keywords, |first, this| {
            format!("a creature card with {first} was exiled with {this}'s delve ability")
        })
    }

    /// "If [a card had flying], [objects] has flying. The same is true for ...", for each of
    /// `keywords`: `had` says the condition from the first keyword's name and this object's.
    pub(super) fn has_each_of(
        &mut self,
        objects: Objects,
        keywords: crate::Keywords,
        had: impl FnOnce(&str, &str) -> String,
    ) -> Option<String> {
        let names = borrowed_names(keywords, false);
        let (first, rest) = names.split_first()?;
        let condition = had(first, &self.this);
        let has = if self.is_plural(objects) {
            "have"
        } else {
            "has"
        };
        let who = self.modified_objects(objects);
        let said = format!("if {condition}, {who} {has} {first}");
        Some(if rest.is_empty() {
            said
        } else {
            format!(
                "{said}. The same is true for {}",
                super::words::list(rest, "and")
            )
        })
    }

    /// The cards that keywords are borrowed from: "a card exiled with it", with `this` as the name
    /// of the permanent that exiled them.
    fn borrowed_source(&mut self, from: &crate::LentFrom, this: &str) -> String {
        let kind = Kind::Card(None);
        match *from {
            crate::LentFrom::ExiledWithThis(filter) => {
                let card = self.noun(filter, kind).singular(kind);
                if self.crafted {
                    return format!("an exiled {card} used to craft {this}");
                }
                format!("{} exiled with {this}", super::words::with_article(&card))
            }
            crate::LentFrom::Graveyards(filter) => {
                let card = self.noun(filter, kind).singular(kind);
                format!("{} in a graveyard", super::words::with_article(&card))
            }
            crate::LentFrom::Exile(filter) => {
                let exiled = Kind::Card(Some(Zone::Exile));
                let card = self.noun(filter, exiled).singular(exiled);
                format!("an exiled {card}")
            }
            crate::LentFrom::Battlefield(filter) => {
                let perm = self.permanents_but_its_namesakes(filter);
                format!("one of {perm}")
            }
            crate::LentFrom::ChosenPermanent => self.chosen_permanent(),
            crate::LentFrom::LastChosen => "the last chosen card".to_owned(),
            crate::LentFrom::Carried => "that card".to_owned(),
            crate::LentFrom::Target(spec) => self.objects(Objects::Target(spec)),
            crate::LentFrom::DelvePayment => {
                format!("a creature card exiled with {this}'s delve ability")
            }
            crate::LentFrom::RemovedFromDraft(card) => Self::removed_from_draft(card),
            crate::LentFrom::LibraryTop(_) => "the top card of your library".to_owned(),
        }
    }

    /// The permanents a filter accepts, with a part that leaves out those named as the permanent
    /// with the ability said last: "creatures you control that don't have the same name as this
    /// creature".
    fn permanents_but_its_namesakes(&mut self, filter: Filter) -> String {
        const NAMESAKE: Filter = Filter::Not(&Filter::SameNameAs(&Objects::This));
        const OTHER: Filter = Filter::Not(&Filter::OneOf(&Objects::This));
        let kind = Kind::of_zone(Zone::Battlefield);
        let Filter::All(parts) = filter else {
            return self.noun(filter, kind).plural(kind);
        };
        let mut noun = Noun::default();
        for &part in parts
            .iter()
            .filter(|&&part| part != NAMESAKE && part != OTHER)
        {
            self.add(&mut noun, part, kind);
        }
        // "Each other creature with a +1/+1 counter on it."
        if parts.contains(&OTHER) {
            return format!("each other {}", noun.singular(kind));
        }
        let permanents = noun.plural(kind);
        if parts.contains(&NAMESAKE) {
            format!(
                "{permanents} that don't have the same name as {}",
                self.this
            )
        } else {
            permanents
        }
    }
}

/// "Flashback. The flashback cost is equal to that card's mana cost" or "flashback {1}", as
/// Iroh, Grand Lotus says both.
pub(super) fn flashback(cost: FlashbackCost) -> String {
    match cost {
        FlashbackCost::ItsManaCost => {
            "flashback. The flashback cost is equal to that card's mana cost".to_owned()
        }
        FlashbackCost::Generic(n) => format!("flashback {{{n}}}"),
        FlashbackCost::Mana(cost) => format!("flashback {}", crate::mana_text(cost)),
    }
}

/// The names of the keywords in `set`, and "protection" if `protection`, as "The same is true for
/// ..." lists them: flying first, then first strike and double strike, then the rest alphabetically
/// (Urborg Scavengers, Soulflayer, Odric). "Hexproof" stands for every "hexproof from [quality]"
/// listed beside it.
fn borrowed_names(set: crate::Keywords, protection: bool) -> Vec<String> {
    let mut names = super::words::keywords(set);
    if set.contains(crate::Keywords::HEXPROOF) {
        names.retain(|name| !name.starts_with("hexproof from"));
    }
    // Every landwalk is "landwalk".
    if set.contains(crate::Keywords::ANY_LANDWALK) {
        let walks = super::words::keywords(crate::Keywords::ANY_LANDWALK);
        names.retain(|name| !walks.contains(name));
        names.push("landwalk".to_owned());
    }
    if protection {
        names.push("protection".to_owned());
    }
    names.sort_by(|a, b| {
        let rank = |s: &str| match s {
            "flying" => 0,
            "fear" => 1,
            "first strike" => 2,
            "double strike" => 3,
            _ => 4,
        };
        rank(a).cmp(&rank(b)).then_with(|| a.cmp(b))
    });
    names
}
