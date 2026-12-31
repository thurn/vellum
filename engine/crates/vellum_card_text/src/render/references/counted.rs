//! The noun of one object a count counts: "creature you control" in "for each creature you
//! control".

use super::super::Ctx;
use super::super::filters::{Kind, Noun, zone_name};
use super::super::words::{plural, with_article};
use super::super::zone_moves::put_there;
use crate::Types;
use crate::characteristics::Subtype;
use crate::effect::{Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::words::Words;

/// Whether `filter` says where or whose the permanents it accepts are, or what they are doing
/// there, so that a count of them needs no "on the battlefield".
fn says_where(filter: Filter) -> bool {
    if let Filter::All(parts) | Filter::AnyOf(parts) = filter {
        parts.iter().any(|&p| says_where(p))
    } else if let Filter::Not(inner) = filter {
        !matches!(inner, Filter::OneOf(_)) && says_where(*inner)
    } else {
        matches!(
            filter,
            Filter::Whose(_)
                | Filter::Owned(_)
                | Filter::Attacking
                | Filter::AttackingYouOrYourPlaneswalkers
                | Filter::AttackingPlayerOrPlaneswalkers(_)
                | Filter::AttackingAlone
                | Filter::AttackingAnotherPlayerThan(_)
                | Filter::AttackingPlayer(_)
                | Filter::ProtectedBy(_)
                | Filter::Blocking
                | Filter::Blocked
                | Filter::Unblocked
                | Filter::AttackedThisCombat
                | Filter::EnlistedThisCombat
                | Filter::TurnedUpThisTurn
                | Filter::Past(_)
                | Filter::ActivatedThisTurn
                | Filter::CouldHaveAttackedThisTurn
                | Filter::BlockedThisTurn
                | Filter::AttackedThisTurn
                | Filter::AttackedOrBlockedSinceYourLastUpkeep
                | Filter::EnteredThisTurn
                | Filter::CameUnderControlThisTurn
                | Filter::EnteredSinceYourLastTurnEnded
                | Filter::DealtDamageThisTurn
                | Filter::DealtNoncombatDamageThisTurn
                | Filter::WasCast
                | Filter::CastThisTurnByYou
                | Filter::RepresentedByCard
                | Filter::PaidWithManaFrom(_)
                | Filter::SpellCastOrdinalThisTurn(_)
                | Filter::AttachedTo(_)
                | Filter::AttachedToPlayer(_)
                | Filter::InCombatWith(..)
                | Filter::AttackingSameAs(_)
                | Filter::OneOf(_)
                | Filter::CreatedWithThis
                | Filter::RingBearer(_)
                | Filter::CrewedByThisThisTurn
                | Filter::BandedWithThis
                | Filter::CrewedOrSaddledThisThisTurn
                | Filter::CrewedThisThisTurn
                | Filter::Targets { .. }
        )
    }
}

impl Ctx {
    /// "The exiled creature card's", before what is read of the cards an ability of this permanent
    /// exiled that pass `filter`.
    pub(in crate::render) fn exiled_card_that_is(&mut self, filter: Filter) -> String {
        let card = Kind::Card(None);
        format!("the exiled {}'s", self.noun(filter, card).singular(card))
    }

    /// The noun of what a count counts in `zone`: "Bird on the battlefield", where the
    /// filter doesn't say whose the Birds are.
    pub(in crate::render) fn counted_noun(&mut self, zone: Zone, filter: Filter) -> Noun {
        let mut noun = self.noun(filter, Kind::of_zone(zone));
        noun.count_either_color(filter, &self.words);
        if zone == Zone::Battlefield && !says_where(filter) {
            noun.before_with("on the battlefield".to_owned());
        }
        noun
    }

    /// "For each charge counter on this artifact", as mana is counted by counters: "Add {C}
    /// for each charge counter on this artifact" (Everflowing Chalice).
    pub(in crate::render) fn for_each_counter(
        &mut self,
        on: Objects,
        counter: crate::CounterKind,
    ) -> String {
        format!(
            "for each {} counter on {}",
            counter.name(),
            self.each_of(on)
        )
    }

    /// "Deals 6 damage to each creature it blocked this combat" (Cathedral Membrane), and of
    /// other blockers "creatures that were blocked by that creature this combat" (Ride Down).
    pub(super) fn blocked_earlier(&mut self, blockers: Objects) -> String {
        if blockers == Objects::This {
            return "each creature it blocked this combat".to_owned();
        }
        let who = self.objects(blockers);
        let who = if who == "it" { "that creature" } else { &who };
        format!("creatures that were blocked by {who} this combat")
    }

    /// "All creatures that blocked or were blocked by it this turn".
    pub(super) fn in_block_this_turn(&mut self, of: Objects) -> String {
        let who = self.objects(of);
        format!("all creatures that blocked or were blocked by {who} this turn")
    }

    /// "Aura" or "Auras": the permanents the filter accepts.
    pub(in crate::render) fn attachment_noun(&mut self, filter: Filter, plural: bool) -> String {
        (self.noun(filter, Kind::Permanent)).phrase_joined(Kind::Permanent, plural, "or")
    }

    /// "The number of Auras you controlled that were attached to it."
    pub(super) fn number_attached(&mut self, filter: Filter) -> String {
        let what = self.was_attached(filter, true);
        format!("the number of {what} that were attached to it")
    }

    /// "The amount of mana from a Cave spent to cast it" ([`crate::PaidAmount::ManaSpentFrom`]).
    pub(super) fn mana_from(&mut self, objects: Objects, from: Subtype) -> String {
        let source = with_article(from.name());
        format!(
            "the amount of mana from {source} spent to cast {}",
            self.cast_object(objects)
        )
    }

    /// "Aura you controlled", or "Auras you controlled" for `several`: what was attached to a
    /// permanent as it died ([`crate::Amount::WereAttached`]), who controls it said of then.
    pub(in crate::render) fn was_attached(&mut self, filter: Filter, several: bool) -> String {
        let noun = self.noun(filter, Kind::Permanent);
        let said = if several {
            noun.plural(Kind::Permanent)
        } else {
            noun.singular_counted(Kind::Permanent)
        };
        said.replacen(" you control", " you controlled", 1)
    }

    /// One of the objects counted, without its article: "creature you control".
    #[allow(clippy::too_many_lines, reason = "one arm for each kind of object")]
    pub(in crate::render) fn one_of_counted(&mut self, objects: Objects) -> String {
        match objects {
            Objects::Those if self.goaded_this_way => "creature goaded this way".to_owned(),
            // "For each card your opponents own in exile", which is all of theirs together.
            Objects::All {
                zone: Zone::Exile,
                filter: Filter::Owned(Players::EachOpponent),
            } => "card your opponents own in exile".to_owned(),
            Objects::All { zone, filter } => {
                let kind = Kind::of_zone(zone);
                let one = self.counted_noun(zone, filter).singular_counted(kind);
                // "For each foretold card you own in exile."
                if zone == Zone::Exile && one.ends_with(" you own") {
                    format!("{one} in exile")
                } else {
                    one
                }
            }
            Objects::And(..) if let Some(one) = Self::one_in_exile_or_graveyard(objects) => one,
            // "For each suspended card you own and each other permanent you control": a
            // suspended card is in exile, so its zone goes unsaid.
            Objects::And(&Objects::All { zone, filter }, &other) if matches!(filter, Filter::All(parts) if parts.contains(&Filter::Suspended)) =>
            {
                let kind = Kind::of_zone(zone);
                let one = self.counted_noun(zone, filter).singular_counted(kind);
                format!("{one} and each {}", self.one_of_counted(other))
            }
            // "For each other creature you control": `objects` would say "each other
            // creature", and "for each each other creature" repeats the word.
            // Said of each permanent a static ability affects, "other" leaves that one out.
            Objects::Other(&Objects::All { zone, filter })
            | Objects::ExceptThose(&Objects::All {
                zone: zone @ Zone::Battlefield,
                filter,
            }) => {
                let kind = Kind::of_zone(zone);
                let noun = self.counted_noun(zone, filter);
                let one = format!("other {}", noun.singular_counted(kind));
                // "For each other creature you control with the same name as that creature": "it"
                // would name the one that is counted.
                match one.strip_suffix(" with the same name as it") {
                    Some(namesake) if matches!(filter, Filter::All(parts) if parts.contains(&Filter::Types(crate::Types::CREATURE))) =>
                    {
                        format!("{namesake} with the same name as that creature")
                    }
                    _ => one,
                }
            }
            Objects::InZoneOf {
                zone,
                players,
                filter,
            } => self.one_in_zone(zone, *players, filter),
            // "For each land card discarded this way", of what the targeted player discarded.
            Objects::Matching(&Objects::DiscardedBy(&Players::Target(_)), filter) => {
                let noun = self.counted_noun(Zone::Graveyard, filter);
                format!(
                    "{} discarded this way",
                    noun.singular_counted(Kind::of_zone(Zone::Graveyard))
                )
            }
            Objects::DrawnThisTurn(&players) => {
                format!("card in {} hand drawn this turn", self.possessive(players))
            }
            // "For each instant and sorcery card exiled with it": the count follows the
            // sentence that names this object, so it is "it".
            // "For each card of the chosen type revealed this way": the cards the instruction
            // before revealed.
            // "For each card put into a graveyard this way": those of the cards the instruction
            // before moved that reached one.
            Objects::Matching(&Objects::Those, Filter::InZone(Zone::Graveyard)) => {
                if (self.destroyed_this_way.as_deref())
                    .is_some_and(|kind| kind.ends_with("creature"))
                {
                    "creature that died this way".to_owned()
                } else {
                    "card put into a graveyard this way".to_owned()
                }
            }
            // "For each land card put into their graveyard this way", of the cards just milled.
            Objects::Matching(
                &Objects::Those,
                Filter::All(&[filter, Filter::InZone(Zone::Graveyard)]),
            ) if self.done_this_way == Some("milled") => {
                let card = Kind::Card(None);
                let noun = self.noun(filter, card).singular(card);
                format!("{noun} {}", self.put_into_graveyard_this_way())
            }
            // "For each card returned to your hand this way": those of the cards the return
            // before moved that are yours and in a hand.
            Objects::Matching(
                &Objects::Those,
                Filter::All(&[Filter::InZone(Zone::Hand), Filter::Owned(&Players::You)]),
            ) => "card returned to your hand this way".to_owned(),
            // "For each creature dealt damage this way": those the instruction before
            // damaged.
            Objects::Matching(&Objects::Those, Filter::Types(Types::CREATURE))
                if self.dealt_damage_this_way =>
            {
                "creature dealt damage this way".to_owned()
            }
            Objects::Matching(&Objects::Those, filter)
                if self.done_this_way == Some("put into a graveyard") =>
            {
                let card = Kind::Card(None);
                let noun = self.noun(filter, card).singular(card);
                format!("{noun} put into a graveyard this way")
            }
            Objects::Matching(&Objects::Those, filter) => {
                let card = Kind::Card(None);
                let how = self
                    .done_this_way
                    .filter(|&how| matches!(how, "exiled" | "milled"))
                    .unwrap_or("revealed");
                format!("{} {how} this way", self.noun(filter, card).singular(card))
            }
            Objects::Matching(&Objects::ExiledWithThis, filter) => {
                let card = Kind::Card(None);
                format!("{} exiled with it", self.noun(filter, card).singular(card))
            }
            // "For each artifact sacrificed this way": what the ability's own cost took.
            Objects::Paid(crate::CostAction::Sacrifice)
                if let Some(chosen) = self.ability.and_then(|a| a.cost().chosen_sacrifice()) =>
            {
                let kind = Kind::Permanent;
                // The source went with "any number of other non-Eldrazi creatures", and only the
                // others had to be that: "each creature sacrificed this way".
                let source_too =
                    (self.ability).is_some_and(|a| a.cost().sacrifices_this_and_others());
                let filter = match chosen.filter {
                    Filter::All(&[kind @ Filter::Types(_), ..]) if source_too => kind,
                    filter => filter,
                };
                let noun = self.noun(filter, kind).singular(kind);
                format!("{noun} sacrificed this way")
            }
            other @ (Objects::This
            | Objects::Target(_)
            | Objects::AttachedTo
            | Objects::Those
            | Objects::VoteLeaders
            | Objects::Each
            | Objects::LastOfThose
            | Objects::GotCounters
            | Objects::LookedAt
            | Objects::Sacrificed
            | Objects::DestroyedBySpell
            | Objects::CounteredSources
            | Objects::SourcesToCounter
            | Objects::Tapped
            | Objects::Milled
            | Objects::Discarded
            | Objects::DiscardedBy(_)
            | Objects::MovedForPlayer(_)
            | Objects::ExiledThisWay
            | Objects::ExiledForThisCost
            | Objects::CreatedThisWay
            | Objects::PutIntoGraveyardThisWay
            | Objects::TriggeredOn
            | Objects::TriggeredOnIn(_)
            | Objects::TriggeringSpellTarget
            | Objects::TriggeredDealer
            | Objects::ThisIn(_)
            | Objects::Granter
            | Objects::Creator
            | Objects::AttachedToOf(_)
            | Objects::ExiledWithThis
            | Objects::LastExiledCreatureWithThis
            | Objects::ChosenPermanent
            | Objects::Pair
            | Objects::And(..)
            | Objects::RevealedBy(_)
            | Objects::RevealedAsNamed
            | Objects::LibraryTop { .. }
            | Objects::LibraryBottom { .. }
            | Objects::AllButLibraryBottom { .. }
            | Objects::TopOfYourGraveyard(_)
            | Objects::GraveyardTop { .. }
            | Objects::GraveyardBottom(_)
            | Objects::Matching(..)
            | Objects::ExceptThose(_)
            | Objects::BandedWith(_)
            | Objects::BlockedEarlierBy(_)
            | Objects::BlockedThisTurnBy(_)
            | Objects::BlockedOrWasBlockedByThisTurn(_)
            | Objects::ExceptThoseOf(..)
            | Objects::PutOntoBattlefieldWithThis
            | Objects::AssimilatedWithThis
            | Objects::DiedThisTurnDamagedByThis
            | Objects::NotedByThisStill(_)
            | Objects::Convoked
            | Objects::WasAttachedToThis(_)
            | Objects::WasAttachedToTarget(..)
            | Objects::HostOfTarget(_)
            | Objects::OtherExiledWithThis
            | Objects::Carried
            | Objects::CarriedPart(_)
            | Objects::CarriedYouControl
            | Objects::CardsIn { .. }
            | Objects::Everywhere(_)
            | Objects::Paid(_)
            | Objects::Other(_)) => self.objects(other),
        }
    }

    /// The objects whose number is taken: "creatures on the battlefield".
    pub(in crate::render) fn tallied(&mut self, objects: Objects) -> String {
        if let Some(cards) = self.types_or_adventures(objects) {
            cards
        } else if objects == Objects::Paid(crate::CostAction::Exile) {
            // What the ability's own cost took is counted only where it takes "one or more".
            "cards exiled this way".to_owned()
        } else if objects == Objects::Paid(crate::CostAction::Tap)
            && let Some(filter) = self.face.and_then(|face| {
                face.additional_cost.iter().find_map(|part| match part {
                    crate::CostPart::Chosen(crate::CostAction::Tap, chosen) => Some(chosen.filter),
                    _ => None,
                })
            })
        {
            // What a spell's own cost tapped is counted only where it taps "any number".
            let noun = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
            format!("{noun} tapped this way")
        } else if let Objects::All {
            zone: Zone::Battlefield,
            filter,
        } = objects
        {
            let noun = self.counted_noun(Zone::Battlefield, filter);
            joined_pair(filter, noun.some_of_each(Kind::Permanent), &self.words)
        } else if let Objects::Other(&Objects::All {
            zone: Zone::Battlefield,
            filter,
        }) = objects
        {
            let noun = self.counted_noun(Zone::Battlefield, filter);
            format!("other {}", noun.some_of_each(Kind::Permanent))
        } else {
            self.counted_objects(objects)
        }
    }

    /// "Creature card in your graveyard", or "card in your opponents' hands" of all of them.
    /// A permanent is not a card in a player's battlefield: "attacking creature they control".
    fn one_in_zone(&mut self, zone: Zone, players: Players, filter: Filter) -> String {
        if zone == Zone::Battlefield {
            let mut noun = self.noun(filter, Kind::Permanent);
            noun.count_either_color(filter, &self.words);
            let one = noun.singular_counted(Kind::Permanent);
            let controls = match players {
                Players::EachOpponent => "your opponents control".to_owned(),
                Players::ThatPlayer => "they control".to_owned(),
                other => self.controls(other, true),
            };
            return format!("{one} {controls}");
        }
        let (owner, zone) = if players == Players::EachOpponent {
            ("your opponents'".to_owned(), plural(zone_name(zone)))
        } else {
            (self.possessive(players), zone_name(zone).to_owned())
        };
        // "Nonland card in that player's graveyard that was put there from the battlefield this
        // turn".
        if let Some(put_there) = put_there(filter, false) {
            let kind = Kind::Card(Some(Zone::Graveyard));
            let card = self.noun(filter, kind).every(kind, false);
            return format!("{card} in {owner} {zone} {put_there}");
        }
        let noun = self.noun(filter, Kind::Card(None));
        format!("{} in {owner} {zone}", noun.every(Kind::Card(None), false))
    }
}

/// `text`, which counts the permanents `filter` accepts, as it joins two kinds. Two creature
/// types are "Wolves and Werewolves". A subtype beside a card type is "permanents you control
/// that are Spirits and/or enchantments".
fn joined_pair(filter: Filter, text: String, words: &Words) -> String {
    let Filter::All(all) = filter else {
        return text;
    };
    // "Untapped artifacts, creatures, and lands you control": one list of permanents, each
    // counted once, so it takes "and".
    let untapped_kinds = all.contains(&Filter::Not(&Filter::Tapped))
        && all.iter().any(|part| {
            matches!(
                *part,
                Filter::AnyOf(&[Filter::Types(_), Filter::Types(_), Filter::Types(_)])
            )
        });
    if untapped_kinds {
        return text.replacen(" and/or ", " and ", 1);
    }
    let pair = all.iter().find_map(|part| match *part {
        Filter::AnyOf(&[first, second]) => Some((first, second)),
        _ => None,
    });
    match pair {
        Some((Filter::SubtypeWord(first), Filter::SubtypeWord(second)))
            if [first, second]
                .iter()
                .all(|word| word.read(words).card_type().intersects(Types::CREATURE)) =>
        {
            text.replacen(" and/or ", " and ", 1)
        }
        Some((Filter::SubtypeWord(_), Filter::Types(_))) => match text.strip_suffix(" you control")
        {
            Some(kinds) => format!("permanents you control that are {kinds}"),
            None => text,
        },
        _ => text,
    }
}
