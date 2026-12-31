//! What the expressions of an effect say: which players ([`Players`]), which objects
//! ([`Objects`]), how many ([`Amount`]).

use super::Ctx;
use super::filters::{Kind, chosen_pronoun, zone_name, zone_of};
use super::noted;
use super::words::{list, plural};
use crate::characteristics::Types;
use crate::effect::{Amount, CarriedPart, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::index::SpecIx;
use crate::target::TargetKind;
use crate::trigger::Subject;

mod aggregate;
mod amount_words;
mod carried;
pub(super) mod count_of;
mod counted;
mod namesakes;
mod one;
mod players;
mod plural;
mod possessive;
mod quantity;
mod shared_color;
mod triggered;
mod zones;

pub(super) use zones::mentions_owner;

pub(super) use aggregate::{are_rooms, with_different};

impl Ctx {
    /// What mana was spent to cast: the object that says so is "it", as Bat Colony's "spent to
    /// cast it", and so is the spell the ability triggered on, as in Smaug, Wicked Worm's text.
    fn cast_object(&mut self, objects: Objects) -> String {
        if matches!(objects, Objects::This | Objects::TriggeredOn) {
            self.naming(objects, "it".to_owned())
        } else {
            self.objects(objects)
        }
    }

    /// The `n`th target: its phrase the first time it is said, `None` after.
    pub(super) fn target(&mut self, n: SpecIx) -> Option<String> {
        let spec = *self.targets.get(n.index())?;
        let said = self.mentioned.get_mut(n.index())?;
        if *said {
            return None;
        }
        *said = true;
        let phrase = (self.counted_target(n)).unwrap_or_else(|| self.target_phrase(spec));
        let phrase = self.each_of_the_targets(spec.several(), phrase);
        Some(self.naming(Objects::Target(n), phrase))
    }

    /// Whether the `n`th target may be several objects or players.
    pub(super) fn target_is_plural(&self, n: SpecIx) -> bool {
        self.targets
            .get(n.index())
            .is_some_and(|spec| spec.several())
    }

    /// Objects as the object of a verb: "target creature" the first time and "it" after,
    /// "this creature", "all creatures", "the cards exiled with this artifact".
    pub(super) fn objects(&mut self, objects: Objects) -> String {
        let said = self.objects_named(objects);
        self.naming(objects, said)
    }

    #[allow(clippy::too_many_lines, reason = "one arm per kind of objects")]
    fn objects_named(&mut self, objects: Objects) -> String {
        match objects {
            // The one card a permanent that died or was exiled became.
            Objects::And(&Objects::TriggeredOnIn(_), &Objects::TriggeredOnIn(_)) => "it".to_owned(),
            Objects::This => {
                // "It" no longer means the discarded card once this object is named.
                self.those_named = self.those_named.or(self.discarded);
                self.this_word()
            }
            Objects::Target(n) => self.target(n).unwrap_or_else(|| self.pronoun(n)),
            Objects::AttachedTo => self.attached_to(),
            Objects::Those if self.put_from_hand.is_some() && self.those_named.is_none() => {
                self.put_from_hand.clone().unwrap_or_default()
            }
            Objects::Those if self.bolstered && !self.plural => "the chosen creature".to_owned(),
            Objects::Those => match (self.those_named, self.plural) {
                (Some(true), _) => "the discarded cards",
                (Some(false), _) => "the discarded card",
                (None, true) if self.flipped_until_loss => "those tokens",
                (None, true) => "them",
                (None, false) => "it",
            }
            .to_owned(),
            Objects::LastOfThose | Objects::CarriedPart(CarriedPart::First) => "that card".into(),
            Objects::LookedAt => "the rest".to_owned(),
            Objects::GotCounters => "each permanent that had counters put on it this way".into(),
            Objects::Matching(&Objects::GotCounters, filter) => {
                let kind = Kind::Permanent;
                let permanent = self.noun(filter, kind).singular(kind);
                format!("each {permanent} that had counters put on it this way")
            }
            Objects::Sacrificed if self.sacrificed_this => self.objects_named(Objects::This),
            Objects::Sacrificed => self.sacrificed_noun(),
            Objects::DestroyedBySpell => "the cards put into a graveyard this way".to_owned(),
            Objects::CounteredSources | Objects::SourcesToCounter => "that permanent".to_owned(),
            // The condition stands before the permanent it is about.
            // "Destroy each of those creatures that didn't attack this turn", of the set a
            // filter named as the delayed ability was made.
            Objects::Matching(&Objects::Carried, Filter::Not(&Filter::AttackedThisTurn))
                if matches!(
                    self.carried_object(),
                    Some(Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::Types(Types::CREATURE)
                            | Filter::All([Filter::Types(Types::CREATURE), ..]),
                    })
                ) =>
            {
                "each of those creatures that didn't attack this turn".to_owned()
            }
            // "Those creatures", of the permanents that the spell cast targets.
            Objects::Matching(&Objects::Carried, filter)
                if (self.trigger).is_some_and(crate::Trigger::reads_targets_of_a_cast) =>
            {
                let targets = self.noun(filter, Kind::Permanent);
                format!("those {}", targets.plural(Kind::Permanent))
            }
            Objects::Matching(&Objects::CounteredSources, filter) => {
                let kind = Kind::Permanent;
                let of = self.noun(filter, kind).indefinite(kind);
                format!("if an ability of {of} is countered this way, that permanent")
            }
            Objects::Tapped => "the permanents tapped this way".to_owned(),
            Objects::Milled | Objects::Discarded => "those cards".to_owned(),
            Objects::VoteLeaders => "each card with the most votes or tied for most votes".into(),
            Objects::ExiledThisWay => "cards exiled this way".to_owned(),
            Objects::ExiledForThisCost => "the exiled cards".to_owned(),
            // "For as long as that Attraction is on the battlefield, ... copy the exiled card": what
            // the ability carries beside the permanent it is about.
            Objects::CarriedPart(CarriedPart::Others)
                if self.trigger.is_some_and(|trigger| {
                    trigger.until == Some(crate::Duration::WhileFirstCarriedRemains)
                }) =>
            {
                "the exiled card".to_owned()
            }
            Objects::ExceptThose(&Objects::ExiledThisWay)
            | Objects::CarriedPart(CarriedPart::Others) => {
                "the other cards exiled this way".to_owned()
            }
            // Exiled together: "that player owns this card and you own the other exiled card".
            Objects::Matching(&Objects::ExiledThisWay, Filter::OneOf(&Objects::ThisIn(_))) => {
                "this card".to_owned()
            }
            Objects::Matching(
                &Objects::ExiledThisWay,
                Filter::Not(&Filter::OneOf(&Objects::ThisIn(_))),
            ) => "the other exiled card".to_owned(),
            Objects::Matching(&Objects::ExiledThisWay, filter) => {
                let kind = Kind::Card(None);
                let card = self.noun(filter, kind).indefinite(kind);
                format!("{card} exiled this way")
            }
            Objects::CreatedThisWay => "all tokens created this way".to_owned(),
            Objects::PutIntoGraveyardThisWay => "cards put into your graveyard this way".to_owned(),
            Objects::Matching(&Objects::PutIntoGraveyardThisWay, filter) => {
                let kind = Kind::Card(None);
                let card = self.noun(filter, kind).indefinite(kind);
                format!("{card} put into your graveyard this way")
            }
            // "For each of those cards, pay 4 life or put the card on top of your library."
            Objects::Each => self
                .each
                .as_ref()
                .map_or("the card", |each| each.reference)
                .to_owned(),
            Objects::TriggeredOn => self.triggered_on(),
            Objects::TriggeredOnIn(zone) => self.triggered_on_in(zone),
            Objects::TriggeringSpellTarget => self.spell_target(),
            Objects::TriggeredDealer => self.damage_dealer(),
            Objects::ThisIn(_) => "this card".to_owned(),
            // The granting card names itself, as one creating a token does (see CR 201.5a).
            Objects::Granter | Objects::Creator => self.name.clone(),
            Objects::ExiledWithThis if self.exiles_one_card() => "the exiled card".to_owned(),
            Objects::ExiledWithThis => self.exiled_with_this("it"),
            Objects::LastExiledCreatureWithThis => noted::LAST_EXILED.to_owned(),
            // Soulbond's "each of those creatures": the creature and the one it is paired with.
            Objects::Pair => "each of those creatures".to_owned(),
            Objects::ChosenPermanent => self.chosen_permanent(),
            // "This card and target land card", or a list of three or more.
            // "At end of combat, destroy it and all creatures it blocked this turn": this and
            // the attackers that it blocked.
            Objects::And(&Objects::This, &Objects::BlockedEarlierBy(&Objects::This)) => {
                "it and all creatures it blocked this turn".to_owned()
            }
            Objects::And(one, other) => {
                if let Some(said) = self.pair_by_name(*one, *other) {
                    return said;
                }
                let mut parts = vec![self.objects(*one)];
                let mut rest = *other;
                while let Objects::And(next, after) = rest {
                    parts.push(self.objects(*next));
                    rest = *after;
                }
                parts.push(self.objects(rest));
                list(&parts, "and")
            }
            Objects::LibraryTop { players, count } => self.top_cards(*players, *count),
            Objects::TopOfYourGraveyard(1) => "the top card of your graveyard".to_owned(),
            Objects::TopOfYourGraveyard(count) => {
                format!(
                    "the top {} cards of your graveyard",
                    super::words::number(count)
                )
            }
            Objects::GraveyardTop { players, filter } => {
                let whose = self.possessive(*players);
                if filter == Filter::Any {
                    format!("the top card of {whose} graveyard")
                } else {
                    let noun = self
                        .noun(filter, Kind::Card(None))
                        .singular(Kind::Card(None));
                    format!("the top {noun} of {whose} graveyard")
                }
            }
            Objects::GraveyardBottom(players) => {
                let whose = self.possessive(*players);
                format!("the bottom card of {whose} graveyard")
            }
            Objects::LibraryBottom { players, count } => self.bottom_cards(*players, *count),
            Objects::AllButLibraryBottom { players, count } => {
                let kept = self.bottom_cards(*players, Amount::Fixed(count));
                format!("all but {kept}")
            }
            Objects::ExceptThose(&Objects::ExiledWithThis) => {
                format!("other cards exiled with {}", self.this)
            }
            Objects::ExceptThose(&Objects::Other(&Objects::All { zone, filter })) => {
                self.others_but_chosen(zone, filter)
            }
            Objects::ExceptThose(objects) => self.except_those(*objects),
            Objects::ExceptThoseOf(objects, players) => {
                let who = self.player(*players);
                format!(
                    "{} other than those {who} controlled",
                    self.objects(*objects)
                )
            }
            // "Put a stun counter on each of those creatures you don't control", of the
            // targets before.
            Objects::Matching(&Objects::Target(spec), Filter::Whose(&Players::EachOpponent)) => {
                let kind = Kind::Permanent;
                let filter =
                    (self.targets.get(spec.index())).map_or(Filter::Any, |spec| spec.filter);
                let noun = self.noun(filter, kind).plural(kind);
                format!("each of those {noun} you don't control")
            }
            // "Creatures tapped this way".
            Objects::Matching(&Objects::Tapped, filter) => {
                let noun = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
                format!("{noun} tapped this way")
            }
            // "The nonland card they exiled".
            Objects::Matching(&Objects::MovedForPlayer(_), filter) => {
                let noun = self
                    .noun(filter, Kind::Card(None))
                    .singular(Kind::Card(None));
                format!("the {noun} they exiled")
            }
            Objects::Matching(&Objects::Those, Filter::HasSuspend) => {
                "each of those cards that has suspend".to_owned()
            }
            // "Attacking creatures banded with this creature".
            Objects::Matching(&Objects::BandedWith(&named), Filter::Attacking) => {
                format!("attacking creatures banded with {}", self.objects(named))
            }
            Objects::BandedWith(&named) => {
                format!("creatures banded with {}", self.objects(named))
            }
            // "The creature cards among the top ten cards of your library".
            // "Tap all creatures that blocked this creature this turn": of those in a block with
            // it, the ones that blocked.
            Objects::Matching(
                &Objects::BlockedOrWasBlockedByThisTurn(&of),
                Filter::BlockedThisTurn,
            ) => format!("all creatures that blocked {} this turn", self.objects(of)),
            // What never blocked this turn among those in a block with it is what it blocked: an
            // attacking creature doesn't block (CR 509.1a).
            Objects::Matching(
                &Objects::BlockedOrWasBlockedByThisTurn(&of),
                Filter::Not(&Filter::BlockedThisTurn),
            ) => format!(
                "all creatures that were blocked by {} this turn",
                self.objects(of)
            ),
            Objects::Matching(objects, filter) => {
                let kind = Kind::of_matching(*objects);
                let noun = self.noun(filter, kind).plural(kind);
                format!("the {noun} among {}", self.objects(*objects))
            }
            Objects::DiscardedBy(Players::You) => "the card you discarded".to_owned(),
            Objects::DiscardedBy(_) => "the card they discarded".to_owned(),
            Objects::MovedForPlayer(_) => "the creature they exiled".to_owned(),
            Objects::RevealedBy(players) => super::revealed::by(*players).to_owned(),
            Objects::RevealedAsNamed => {
                "each revealed card with the name its player chose".to_owned()
            }
            // The other half of "when the token leaves the battlefield".
            Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::CreatedWithThis,
            } => "the token".to_owned(),
            // What an enchanted Equipment is attached to is named after the condition said so.
            Objects::PutOntoBattlefieldWithThis
            | Objects::AttachedToOf(_)
            | Objects::HostOfTarget(_) => "that creature".to_owned(),
            Objects::AssimilatedWithThis => format!("the Borg assimilated with {}", self.this),
            Objects::DiedThisTurnDamagedByThis => "that card".to_owned(),
            Objects::NotedByThisStill(kind) => format!(
                "the permanents that {} counter was put onto with {this} but that none has been \
                 removed from with {this}",
                super::words::with_article(kind.name()),
                this = self.this
            ),
            Objects::Convoked => "each creature that convoked it".to_owned(),
            Objects::BlockedEarlierBy(&blockers) => self.blocked_earlier(blockers),
            Objects::BlockedOrWasBlockedByThisTurn(&of) => self.in_block_this_turn(of),
            Objects::BlockedThisTurnBy(&of) => {
                format!(
                    "all creatures that were blocked by {} this turn",
                    self.objects(of)
                )
            }
            Objects::WasAttachedToThis(&filter) => {
                let noun = self
                    .noun(filter, Kind::Permanent)
                    .indefinite(Kind::Permanent);
                let this = self.objects(Objects::This);
                format!("{noun} that was attached to {this}")
            }
            Objects::WasAttachedToTarget(target, &filter) => {
                let all = self.every_object(Zone::Battlefield, filter, true);
                let it = self.objects(Objects::Target(target));
                format!("all {all} that were attached to {it}")
            }
            Objects::OtherExiledWithThis => "the other".to_owned(),
            Objects::DrawnThisTurn(&players) => self.drawn_this_turn(players),
            Objects::Carried
                if self
                    .trigger
                    .is_some_and(|trigger| matches!(trigger.subject, Subject::Carried(_))) =>
            {
                "it".to_owned()
            }
            Objects::Carried | Objects::CarriedYouControl
                if self.carried_tokens_plural.is_none() && self.put_from_hand.is_some() =>
            {
                self.put_from_hand.clone().unwrap_or_default()
            }
            Objects::Carried | Objects::CarriedYouControl => self.carried_reference(),
            Objects::All { zone, filter } => {
                // "Its" would now mean one of these.
                self.this_named.set(false);
                let said = self.all_objects(zone, filter);
                self.said_one_at_a_time(filter, said)
            }
            Objects::InZoneOf {
                zone,
                players,
                filter,
            } => self.objects_in_zone(zone, *players, filter),
            Objects::CardsIn { players, zones } => {
                let owner = self.possessive(*players);
                let names: Vec<String> = zones.iter().map(|&z| zone_name(z).to_owned()).collect();
                format!("{owner} {}", list(&names, "and"))
            }
            Objects::Paid(action) => self.paid_noun(action),
            Objects::Everywhere(filter) => self.everywhere(filter),
            // "Each other creature": one at a time, so the verb after it is singular.
            Objects::Other(&Objects::All { zone, filter }) => {
                self.this_named.set(false);
                let kind = Kind::of_zone(zone);
                format!("each other {}", self.noun(filter, kind).singular(kind))
            }
            Objects::Other(objects) => {
                format!("{} other than {}", self.objects(*objects), self.this)
            }
        }
    }

    /// Objects as they are counted: "creatures you control", "cards in your graveyard".
    #[allow(clippy::too_many_lines, reason = "one arm per kind of objects")]
    pub(super) fn counted_objects(&mut self, objects: Objects) -> String {
        match objects {
            Objects::All { zone, filter } => {
                let kind = Kind::of_zone(zone);
                let noun = self.noun(filter, kind).plural(kind);
                if matches!(zone, Zone::Library | Zone::Hand | Zone::Graveyard)
                    && !mentions_owner(filter)
                {
                    format!("{noun} in all {}s", zone_name(zone))
                } else if zone == Zone::Exile {
                    // "The number of cards you own in exile".
                    format!("{noun} in exile")
                } else {
                    noun
                }
            }
            Objects::InZoneOf {
                zone: Zone::Battlefield,
                players,
                filter,
            } => {
                let mut noun = self.noun(filter, Kind::Permanent);
                noun.count_either_color(filter, &self.words);
                let several = noun.plural(Kind::Permanent);
                format!("{several} {}", self.controls(*players, true))
            }
            Objects::InZoneOf {
                zone,
                players,
                filter,
            } => {
                let noun = self.noun(filter, Kind::Card(None));
                let cards = noun.every(Kind::Card(None), true);
                if *players == Players::EachPlayer {
                    format!("{cards} in all {}s", zone_name(zone))
                } else if *players == Players::EachOpponent {
                    // "The number of cards in your opponents' graveyards": all of them together.
                    format!("{cards} in your opponents' {}", plural(zone_name(zone)))
                } else {
                    let owner = self.possessive(*players);
                    format!("{cards} in {owner} {}", zone_name(zone))
                }
            }
            Objects::Other(&Objects::All { zone, filter })
            | Objects::ExceptThose(&Objects::All {
                zone: zone @ Zone::Battlefield,
                filter,
            }) => {
                let kind = Kind::of_zone(zone);
                format!("other {}", self.noun(filter, kind).plural(kind))
            }
            Objects::DrawnThisTurn(&players) => {
                format!("cards in {} hand drawn this turn", self.possessive(players))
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
            | Objects::BlockedEarlierBy(_)
            | Objects::BandedWith(_)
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

    /// The object the ability is on, or "it" when the preceding text identifies it.
    pub(super) fn this_word(&self) -> String {
        let it_next = self.it_next.replace(false);
        self.this_named.set(true);
        let said = if self.this_is_it || it_next {
            "it".to_owned()
        } else {
            self.this.clone()
        };
        self.naming(Objects::This, said)
    }

    /// A target said before: "it", or "them" for several, and "that player" for a player.
    fn pronoun(&self, n: SpecIx) -> String {
        if let Some(chosen) = chosen_pronoun(self.targets, n.index()) {
            return chosen.to_owned();
        }
        if self.says_that_creature(n) {
            return "that creature".to_owned();
        }
        match self.targets.get(n.index()) {
            Some(spec) if spec.kind == TargetKind::Player => "that player".to_owned(),
            Some(spec) if spec.several() => "them".to_owned(),
            _ => "it".to_owned(),
        }
    }
}
