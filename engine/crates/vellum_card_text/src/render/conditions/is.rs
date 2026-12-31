//! Wording for a condition that an object is of a kind or has a status: "if it's a land
//! card", "if this creature isn't saddled".

use super::super::filters::{Kind, MOST_COMMON_COLOR};
use super::super::words::{be, list, was, with_article};
use super::{Ctx, kind_of, whole_zone};
use crate::cost::CostAction;
use crate::counter::CounterKind;
use crate::effect::{Amount, Comparison, Condition, Objects};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::render::Attached;
use crate::target::TargetKind;
use crate::trigger::{Subject, TriggerEvent};
use crate::{Reference, ReferenceNoun};

impl Ctx {
    /// "If a Rat is attacking", "if a white creature is attacking": a count of at least one
    /// attacking permanent, whoever controls it.
    pub(super) fn one_is_attacking(
        &mut self,
        left: Amount,
        comparison: Comparison,
        right: Amount,
    ) -> Option<String> {
        let (
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: filter @ Filter::All(parts),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ) = (left, comparison, right)
        else {
            return None;
        };
        // "You control an attacking creature" keeps who controls it.
        if !parts.contains(&Filter::Attacking)
            || parts.iter().any(|part| matches!(part, Filter::Whose(_)))
        {
            return None;
        }
        let noun = self.noun(filter, Kind::Permanent);
        let said = noun.singular(Kind::Permanent);
        if !said.contains("attacking ") {
            return None;
        }
        let one = with_article(&said.replacen("attacking ", "", 1));
        Some(format!("{one} is attacking"))
    }

    /// "Any of those creatures have power or toughness equal to the chosen number": one at least of
    /// the attackers that the trigger is about has what the filter says. `None` for a filter that
    /// says anything but what they have.
    pub(super) fn any_attacker_has(
        &mut self,
        left: Amount,
        comparison: Comparison,
        right: Amount,
    ) -> Option<String> {
        let (
            Amount::Count(&Objects::Matching(Objects::Carried, filter)),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ) = (left, comparison, right)
        else {
            return None;
        };
        if self
            .trigger
            .is_some_and(|t| t.event == crate::TriggerEvent::OpponentsHitTogether)
        {
            let noun = self.noun(filter, Kind::Permanent).singular(Kind::Permanent);
            return Some(format!(
                "any of that damage was dealt by {}",
                with_article(&noun)
            ));
        }
        if !self.carries_attackers() {
            return None;
        }
        let noun = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
        let has = noun.strip_prefix("permanents with ")?;
        Some(format!("any of those creatures have {has}"))
    }

    /// "The Aetherspark is attached to a creature": what an Equipment asks of its host, which its
    /// text says of itself. `None` for any other condition.
    fn equipment_on_a_creature(&self, objects: Objects, filter: Filter) -> Option<String> {
        let equipment = self.face.is_some_and(|face| {
            (face.subtypes.read(&self.words)).contains(crate::Subtype::Equipment)
        });
        (equipment
            && objects == Objects::AttachedTo
            && filter == Filter::Types(crate::Types::CREATURE))
        .then(|| format!("{} is attached to a creature", self.this_word()))
    }

    /// "Enchanted Equipment is attached to a creature", asked of another permanent's host.
    fn host_is_a_creature(&mut self, objects: Objects, filter: Filter) -> Option<String> {
        match objects {
            Objects::AttachedToOf(&inner) if filter == Filter::Types(crate::Types::CREATURE) => {
                Some(format!("{} is attached to a creature", self.objects(inner)))
            }
            _ => None,
        }
    }

    /// "There is an instant card and a sorcery card in your graveyard."
    pub(super) fn same_graveyard(&mut self, conditions: &[Condition]) -> Option<String> {
        if conditions.len() < 2 {
            return None;
        }
        let mut filters = Vec::with_capacity(conditions.len());
        let mut owner = None;
        for condition in conditions {
            let Condition::Compare(Amount::Count(objects), Comparison::AtLeast, Amount::Fixed(1)) =
                *condition
            else {
                return None;
            };
            let (players, filter) = if let Objects::InZoneOf {
                zone: Zone::Graveyard,
                players,
                filter,
            } = *objects
            {
                (*players, filter)
            } else if let Objects::Matching(zone, filter) = *objects {
                let (players, Zone::Graveyard) = whole_zone(*zone)? else {
                    return None;
                };
                (players, filter)
            } else {
                return None;
            };
            if owner.is_some_and(|previous| previous != players) {
                return None;
            }
            owner = Some(players);
            filters.push(filter);
        }
        let kind = Kind::Card(None);
        let cards: Vec<_> = filters
            .into_iter()
            .map(|filter| self.noun(filter, kind).indefinite(kind))
            .collect();
        let whose = self.possessive(owner?);
        Some(format!(
            "there is {} in {whose} graveyard",
            list(&cards, "and")
        ))
    }

    /// What was true of a permanent that has since left the battlefield, under the trigger of
    /// its leaving: "it had counters on it", "it was attacking".
    fn said_of_what_left(&self, objects: Objects, filter: Filter) -> Option<String> {
        // "Whenever another creature you control dies, if it had counters on it": what the object
        // that left was.
        if let (Objects::TriggeredOn, Filter::WithCounter(kind)) = (objects, filter)
            && matches!(
                self.trigger.map(|trigger| trigger.event),
                Some(TriggerEvent::Dies | TriggerEvent::Leaves)
            )
        {
            let any = self.any_counter_had();
            let counters = kind.map_or_else(
                || any.to_owned(),
                |kind| with_article(&format!("{} counter", kind.name())),
            );
            let it = self.naming(objects, "it".to_owned());
            return Some(format!("{it} had {counters} on it"));
        }
        // "When this creature dies, if it wasn't a Demon": what it was as it died.
        if let (Objects::TriggeredOn, Filter::SubtypeWord(word)) = (objects, filter)
            && self.trigger.map(|trigger| trigger.event) == Some(TriggerEvent::Dies)
        {
            let name = with_article(word.read(&self.words).name());
            let it = self.naming(objects, "it".to_owned());
            return Some(format!("{it} was {name}"));
        }
        // "Draw a card if it was attacking": what the creature that left was.
        if filter == Filter::Attacking
            && (objects == Objects::TriggeredOn
                || objects == Objects::This
                    && self
                        .trigger
                        .is_some_and(|trigger| matches!(trigger.subject, Subject::This)))
            && matches!(
                self.trigger.map(|trigger| trigger.event),
                Some(TriggerEvent::Dies | TriggerEvent::Leaves)
            )
        {
            return Some("it was attacking".to_owned());
        }
        None
    }

    /// "If the modified creature was sacrificed": Oracle text names what the cost took by what it
    /// was.
    fn said_of_what_was_sacrificed(&mut self, objects: Objects, filter: Filter) -> Option<String> {
        if !matches!(objects, Objects::Paid(CostAction::Sacrifice)) || filter != Filter::Modified {
            return None;
        }
        let what = self.paid_noun(CostAction::Sacrifice);
        let noun = what.strip_prefix("the sacrificed ")?;
        Some(format!("the modified {noun} was sacrificed"))
    }

    /// Who protects a battle, whether a permanent was activated, and the damage an object dealt or
    /// was dealt: "that creature was dealt damage this turn", "this
    /// creature has dealt damage", "it dealt damage this turn".
    fn said_of_damage(&mut self, objects: Objects, filter: Filter) -> Option<String> {
        // "If an opponent protects it".
        if let Filter::ProtectedBy(players) = filter {
            let who = match *players {
                crate::Players::You => "you protect".to_owned(),
                crate::Players::EachOpponent => "an opponent protects".to_owned(),
                crate::Players::EachPlayer => "a player protects".to_owned(),
                other => format!("{} protects", self.player(other)),
            };
            return Some(format!("{who} {}", self.objects(objects)));
        }
        // "As long as you've put one or more +1/+1 counters on this creature this turn".
        if let Some(what) = counters_put(filter) {
            return Some(format!(
                "you've put {what} on {} this turn",
                self.objects(objects)
            ));
        }
        // "If a Giant, Wizard, or spell you controlled dealt damage to it this turn".
        if let Filter::DealtDamageByMatchingThisTurn(by) = filter {
            let it = self.naming(objects, "it".to_owned());
            let by = self.met_earlier(*by);
            return Some(format!("{by} dealt damage to {it} this turn"));
        }
        // "If that permanent shares a color with the most common color among all permanents ...".
        if filter == Filter::SharesMostCommonColor {
            let it = self.objects(objects);
            return Some(format!("{it} shares a color with {MOST_COMMON_COLOR}"));
        }
        let said = match filter {
            Filter::DealtDamageThisTurn => "was dealt damage this turn",
            Filter::DealtNoncombatDamageThisTurn => "was dealt noncombat damage this turn",
            Filter::HasDealtDamage => "has dealt damage",
            Filter::HasDealtCombatDamage => "has dealt combat damage",
            Filter::DealtDamageAsSourceThisTurn => "dealt damage this turn",
            Filter::ActivatedThisTurn => "was activated this turn",
            _ => return None,
        };
        Some(format!("{} {said}", self.objects(objects)))
    }

    /// The target spec that `objects` names, where it is a permanent's.
    fn target_permanent(&self, objects: Objects) -> Option<crate::TargetSpec> {
        match objects {
            Objects::Target(n) => self
                .targets
                .get(n.index())
                .copied()
                .filter(|spec| spec.kind == TargetKind::Permanent),
            Objects::This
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
            | Objects::RevealedBy(_)
            | Objects::RevealedAsNamed
            | Objects::DrawnThisTurn(_)
            | Objects::Carried
            | Objects::CarriedPart(_)
            | Objects::CarriedYouControl
            | Objects::All { .. }
            | Objects::InZoneOf { .. }
            | Objects::CardsIn { .. }
            | Objects::Everywhere(_)
            | Objects::Paid(_)
            | Objects::Other(_) => None,
        }
    }

    /// "If that artifact is an Equipment", "if it's a land card": a permanent target said
    /// before is "that [kind]", and a card is "it".
    #[allow(
        clippy::too_many_lines,
        reason = "one arm for each kind of object asked about"
    )]
    pub(in crate::render) fn is_condition(&mut self, objects: Objects, filter: Filter) -> String {
        if let Some(said) = self.said_of_damage(objects, filter) {
            return said;
        }
        if let Filter::Stat {
            stat: crate::Stat::Power,
            cmp: crate::Comparison::Equal,
            value: value @ (crate::StatValue::Even | crate::StatValue::Odd),
        } = filter
        {
            let parity = if value == crate::StatValue::Odd {
                "odd"
            } else {
                "even"
            };
            return format!("{}'s power is {parity}", self.objects(objects));
        }
        // "If a land was destroyed this way": asked of the permanents that left the battlefield
        // during the preceding destroy instruction (see CR 608.2h).
        if objects == Objects::DestroyedBySpell {
            let noun = self
                .noun(filter, Kind::Permanent)
                .indefinite(Kind::Permanent);
            return format!("{noun} was destroyed this way");
        }
        // "If a creature card is put into a graveyard this way": asked of those cards among
        // the ones the instruction before moved that reached a graveyard.
        if let Objects::Matching(&Objects::Those, Filter::All(all)) = objects
            && all.contains(&Filter::InZone(crate::Zone::Graveyard))
            && all.contains(&filter)
        {
            let card = Kind::Card(None);
            let noun = self.noun(filter, card).indefinite(card);
            return format!("{noun} is put into a graveyard this way");
        }
        // "If it shares a card type with the exiled card": the one card this object exiled as it
        // entered.
        if let Filter::SharesCardTypeWith(others) = filter {
            let it = self.naming(objects, "it".to_owned());
            let with = if *others == Objects::ExiledWithThis {
                "the exiled card".to_owned()
            } else {
                self.objects(*others)
            };
            return format!("{it} shares a card type with {with}");
        }
        if let Some(said) = self
            .equipment_on_a_creature(objects, filter)
            .or_else(|| self.host_is_a_creature(objects, filter))
        {
            return said;
        }
        if let Some(said) = (self.said_of_what_was_sacrificed(objects, filter))
            .or_else(|| self.said_of_what_left(objects, filter))
        {
            return said;
        }
        // "If you control that creature": controller check on the triggered object.
        if let (Objects::TriggeredOn, Filter::Whose(&crate::Players::You)) = (objects, filter) {
            return format!("you control {}", self.objects(objects));
        }
        // "If that spell targets only this creature".
        if let (Objects::TriggeredOn, Filter::Targets { .. }) = (objects, filter) {
            let card = Kind::Card(None);
            let noun = self.noun(filter, card).indefinite(card);
            if let Some(targets) = noun.strip_prefix("a card that ") {
                return format!("{} {targets}", self.objects(objects));
            }
        }
        // "Whenever another permanent you control is turned face up, if it's a creature".
        if let (Objects::TriggeredOn, Filter::Types(set)) = (objects, filter)
            && (self.trigger).is_some_and(|trigger| trigger.event == TriggerEvent::TurnedFaceUp)
        {
            return format!("it's {}", crate::render::words::a_types(set));
        }
        // "When this dies, if it was a creature": the permanent as it last existed, not the card.
        if let (Objects::TriggeredOn, Filter::Types(set)) = (objects, filter)
            && (self.ability.and_then(|ability| ability.trigger()))
                .is_some_and(|trigger| trigger.event == crate::trigger::TriggerEvent::Dies)
        {
            let it = self.naming(objects, "it".to_owned());
            return format!("{it} was {}", crate::render::words::a_types(set));
        }
        // "Whenever a creature you control dies, if it was enchanted or equipped".
        if objects == Objects::TriggeredOn
            && (self.trigger).is_some_and(|trigger| trigger.event == TriggerEvent::Dies)
            && let Some(was) = match filter {
                Filter::AnyOf([Filter::Enchanted { ours: false }, Filter::Equipped]) => {
                    Some("was enchanted or equipped")
                }
                Filter::Enchanted { ours: false } => Some("was enchanted"),
                Filter::Equipped => Some("was equipped"),
                _ => None,
            }
        {
            return format!("{} {was}", self.naming(objects, "it".to_owned()));
        }
        // "Whenever a creature dies, if an Aura you controlled was attached to it".
        if (objects, filter) == (Objects::TriggeredOn, Filter::EnchantedByYou)
            && (self.trigger).is_some_and(|trigger| trigger.event == TriggerEvent::Dies)
        {
            return format!(
                "an Aura you controlled was attached to {}",
                self.naming(objects, "it".to_owned())
            );
        }
        // "When this dies, if it was a nonland creature", likewise.
        if let (Objects::TriggeredOn, Filter::All(parts)) = (objects, filter)
            && (self.trigger).is_some_and(|trigger| trigger.event == TriggerEvent::Dies)
            && (parts.iter())
                .all(|part| matches!(part, Filter::Types(_) | Filter::Not(Filter::Types(_))))
        {
            let it = self.naming(objects, "it".to_owned());
            let noun = self.noun(filter, Kind::Permanent);
            return format!("{it} was {}", noun.indefinite(Kind::Permanent));
        }
        if let (
            Objects::This,
            Filter::All([Filter::InZone(Zone::Exile), Filter::WithCounter(Some(kind))]),
        ) = (objects, filter)
        {
            let counter = super::super::arrival::render_counters(*kind, 1);
            return format!("{} is exiled with {counter} on it", self.objects(objects));
        }
        if let Filter::WithCounter(kind) = filter
            && let Some(said) = self.has_counter(objects, kind)
        {
            return said;
        }
        // "If it has unearth": an ability the object has.
        if filter == Filter::HasUnearth && !self.is_plural(objects) {
            return format!("{} has unearth", self.objects(objects));
        }
        // "Whenever you cast a creature spell, if it has mutate" and "whenever you discard a card, if
        // it has madness".
        if objects == Objects::TriggeredOn
            && let Some(keyword) = match filter {
                Filter::HasMutate => Some("mutate"),
                Filter::HasMadness => Some("madness"),
                _ => None,
            }
        {
            return format!("{} has {keyword}", self.naming(objects, "it".to_owned()));
        }
        // "If this creature isn't saddled": a status said by its adjective alone. Oracle says
        // "is untapped" rather than "isn't tapped".
        if let Filter::Not(inner) = filter
            && *inner != Filter::Tapped
            && let Some(adjective) = self.noun(*inner, Kind::Permanent).adjectives_only()
        {
            return format!("{} isn't {adjective}", self.objects(objects));
        }
        let permanent = self.target_permanent(objects);
        let (what, kind) = match permanent {
            Some(spec) => {
                let head = self.noun(kind_of(spec.filter), Kind::Permanent);
                // A card that says "that permanent" of a target of two types says it of both.
                let permanent = self.wording.is_some_and(|wording| {
                    wording
                        .references()
                        .iter()
                        .any(|&(_, word)| word == Reference::That(ReferenceNoun::Permanent))
                });
                let said = if permanent {
                    "that permanent".to_owned()
                } else {
                    format!("that {}", head.singular(Kind::Permanent))
                };
                (self.naming(objects, said), Kind::Permanent)
            }
            // "If Hydro-Man is a creature": a permanent's own ability, not a card's in a
            // graveyard.
            None if objects == Objects::This && !self.in_graveyard => {
                (self.objects(objects), Kind::Permanent)
            }
            // "If it's a green creature", of any target.
            None if let Objects::Target(n) = objects
                && (self.targets.get(n.index()))
                    .is_some_and(|spec| spec.kind == TargetKind::PermanentOrPlayer) =>
            {
                (self.objects(objects), Kind::Permanent)
            }
            // "As long as it's a Detective you control", of enchanted creature.
            None if objects == Objects::AttachedTo => (self.objects(objects), Kind::Permanent),
            // "If it's an Angel", of the creature card just returned to the battlefield.
            None if objects == Objects::Those
                && self.done_this_way.is_none()
                && matches!(filter, Filter::SubtypeWord(_))
                && (self.targets.first())
                    .is_some_and(|spec| spec.kind == TargetKind::GraveyardCard) =>
            {
                (self.objects(objects), Kind::Permanent)
            }
            // "If that land is a Mountain", of what entered and made this ability trigger.
            None if objects == Objects::TriggeredOn
                && matches!(filter, Filter::SubtypeWord(_))
                && self
                    .trigger
                    .is_some_and(|t| t.event == TriggerEvent::Enters) =>
            {
                (self.objects(objects), Kind::Permanent)
            }
            // "If the discarded card wasn't a land card".
            None if matches!(objects, Objects::Paid(crate::CostAction::Discard)) => {
                (self.objects(objects), Kind::Card(None))
            }
            // "If the sacrificed permanent was a Vehicle".
            None if matches!(objects, Objects::Paid(_)) => (self.objects(objects), Kind::Permanent),
            None => (self.objects(objects), Kind::Card(None)),
        };
        // "If that creature has flying": a permanent's keyword is something it has.
        if let Filter::Keywords(keywords) = filter
            && kind == Kind::Permanent
            && !self.is_plural(objects)
            && let [keyword] = &crate::render::words::keywords(keywords)[..]
        {
            return format!("{what} has {keyword}");
        }
        // "If that creature has toxic".
        if filter == Filter::WithToxic && !self.is_plural(objects) {
            return format!("{what} has toxic");
        }
        // "If it was a Jace planeswalker spell", of a targeted spell asked about as it was.
        let of_spell = matches!(objects, Objects::Target(n)
            if (self.targets.get(n.index())).is_some_and(|spec| spec.kind == TargetKind::Spell));
        let kind = if self.asked_as_it_was && of_spell {
            Kind::Spell
        } else {
            kind
        };
        // "Whenever this creature attacks, if it's not a Brushwagg, it gets": the creature's own type.
        if objects == Objects::This
            && let Filter::Not(Filter::SubtypeWord(word)) = filter
        {
            let subtype = with_article(word.read(&self.words).name());
            return format!("{} not {subtype}", be(&what, false, true));
        }
        let noun = self.noun(filter, kind);
        // "If that creature has toughness 6 or greater": a permanent's size is what it has.
        if matches!(filter, Filter::Stat { .. })
            && kind == Kind::Permanent
            && !self.is_plural(objects)
            && let Some(size) = noun.indefinite(kind).strip_prefix("a permanent with ")
        {
            return format!("{what} has {size}");
        }
        let noun = noun
            .adjectives_only()
            .unwrap_or_else(|| noun.indefinite(kind));
        // "Equipped creature is a Human or an Angel": the second takes its own article where
        // it differs from the first's.
        let noun = if objects == Objects::AttachedTo
            && let Filter::AnyOf(&[Filter::SubtypeWord(first), Filter::SubtypeWord(second)]) =
                filter
        {
            let first = with_article(first.read(&self.words).name());
            let second = with_article(second.read(&self.words).name());
            if first.starts_with("a ") && second.starts_with("an ") {
                format!("{first} or {second}")
            } else {
                noun
            }
        } else {
            noun
        };
        // "If it was a permanent card": the card the instruction before moved is no longer
        // where it was, so its condition is said in the past.
        let moved = self.asked_as_it_was
            || self.was_taken(objects)
            || objects == Objects::Those && permanent.is_none() && self.done_this_way.is_some();
        let verb = if moved {
            was(&what, self.is_plural(objects))
        } else {
            be(&what, self.is_plural(objects), true)
        };
        format!("{verb} {noun}")
    }

    /// Whether `objects` is what a cost took, said in the past: "if the sacrificed permanent was a
    /// Vehicle". A card that the cost exiled from the top of a library was no object that a player
    /// chose, and is said as it is in exile: "if the exiled card is a snow land".
    fn was_taken(&self, objects: Objects) -> bool {
        let from_library = objects == Objects::Paid(CostAction::Exile)
            && (self.ability).is_some_and(|ability| ability.cost().exiles_top().is_some());
        matches!(objects, Objects::Paid(_)) && !from_library
    }

    /// That an object has a counter on it. It is `None` for several objects,
    /// whose counters other wording describes.
    fn has_counter(&mut self, objects: Objects, kind: Option<CounterKind>) -> Option<String> {
        // "As long as this creature has a counter on it".
        if self.is_plural(objects) {
            return None;
        }
        let counter = kind.map_or_else(
            || "counter".to_owned(),
            |kind| format!("{} counter", kind.name()),
        );
        let counter = with_article(&counter);
        Some(format!("{} has {counter} on it", self.objects(objects)))
    }

    /// "It's a creature card", of the card behind a permanent ([`Condition::CardIs`]), which the
    /// clause before has revealed. The top card of a library is named, as no clause before spoke of
    /// it: "the top card of your library is black".
    pub(super) fn card_is(&mut self, objects: Objects, filter: Filter, holds: bool) -> String {
        let kind = Kind::Card(None);
        if matches!(objects, Objects::LibraryTop { .. }) {
            let what = self.objects(objects);
            let noun = self.noun(filter, kind);
            let noun = (noun.adjectives_only()).unwrap_or_else(|| noun.indefinite(kind));
            return format!("{} {noun}", be(&what, self.is_plural(objects), holds));
        }
        let card = self.noun(filter, kind).indefinite(kind);
        let plural = self.is_plural(objects);
        format!(
            "{} {card}",
            be(if plural { "they" } else { "it" }, plural, holds)
        )
    }

    /// "It was unattached from a Ninja": what the cost unattached the Equipment from.
    pub(super) fn unattached_from(&mut self, filter: Filter, was: &str) -> String {
        let from = self
            .noun(filter, Kind::Permanent)
            .indefinite(Kind::Permanent);
        format!("it {was} unattached from {from}")
    }

    /// "If it isn't a token", "if this creature hasn't dealt damage yet".
    pub(super) fn is_not_condition(&mut self, objects: Objects, filter: Filter) -> String {
        if let Some(said) = self.said_of_what_left(objects, filter) {
            return if said.contains(" was ") {
                said.replacen(" was ", " wasn't ", 1)
            } else {
                said.replacen(" had ", " didn't have ", 1)
            };
        }
        // "As long as it's untapped", never "isn't tapped".
        if filter == Filter::Tapped {
            return self.is_condition(objects, Filter::Not(&Filter::Tapped));
        }
        let what = self.objects(objects);
        if let Some(counters) = counters_put(filter) {
            return format!("you haven't put {counters} on {what} this turn");
        }
        if filter == Filter::HasRampage {
            return format!("{what} doesn't have rampage");
        }
        if filter == Filter::AttackedThisTurn {
            return format!("{what} didn't attack this turn");
        }
        if filter == Filter::BlockedThisTurn {
            return format!("{what} didn't block this turn");
        }
        if filter == Filter::AttackedOrBlockedSinceYourLastUpkeep {
            return format!("{what} didn't attack or block since your last upkeep");
        }
        if filter == Filter::BlockedOrBecameBlockedSinceYourLastUpkeep {
            return format!("{what} hasn't blocked or been blocked since your last upkeep");
        }
        if filter == Filter::AttackedThisCombat {
            return format!("{what} didn't attack this combat");
        }
        if filter == Filter::EnlistedThisCombat {
            return format!("{what} didn't enlist a creature this combat");
        }
        if filter == Filter::WasBlockedThisTurn {
            return format!("{what} wasn't blocked this turn");
        }
        if filter == Filter::AttackedDuringYourLastTurn {
            return format!("{what} didn't attack during your last turn");
        }
        if filter == Filter::AttackedDuringControllersLastTurn {
            return format!("{what} didn't attack during its controller's last turn");
        }
        if filter == Filter::TurnedUpThisTurn {
            return format!("{what} wasn't turned face up this turn");
        }
        if filter == Filter::HasDealtDamage {
            return format!("{what} hasn't dealt damage yet");
        }
        if filter == Filter::HasDealtCombatDamage {
            return format!("{what} hasn't dealt combat damage yet");
        }
        if filter == Filter::DealtDamageAsSourceThisTurn {
            return format!("{what} didn't deal damage this turn");
        }
        // "When this creature dies, if it had no counters on it": what the object that left
        // was.
        if let (Objects::TriggeredOn, Filter::WithCounter(kind)) = (objects, filter)
            && matches!(
                self.trigger.map(|trigger| trigger.event),
                Some(TriggerEvent::Dies | TriggerEvent::Leaves)
            )
        {
            let counters = kind.map_or_else(
                || "counters".to_owned(),
                |kind| format!("{} counters", kind.name()),
            );
            return format!("it had no {counters} on it");
        }
        // "This creature doesn't have a flying counter on it".
        if let Filter::WithCounter(kind) = filter
            && !self.is_plural(objects)
        {
            let counters = kind.map_or_else(
                || "counters".to_owned(),
                |kind| with_article(&format!("{} counter", kind.name())),
            );
            return format!("{what} doesn't have {counters} on it");
        }
        // "This enchantment isn't a creature": a permanent's own ability, not a card's in a
        // graveyard.
        // "If it isn't a creature or Vehicle", of a permanent the ability targets.
        let kind = if objects == Objects::This && !self.in_graveyard
            || self.target_permanent(objects).is_some()
            // "Enchanted artifact isn't a creature", unless the Aura enchants a card.
            || objects == Objects::AttachedTo
                && !matches!(self.attached, Attached::Aura { card: true, .. })
        {
            Kind::Permanent
        } else {
            Kind::Card(None)
        };
        let noun = self.noun(filter, kind);
        let noun = (noun.adjectives_only()).unwrap_or_else(|| noun.indefinite(kind));
        // "If the discarded card wasn't a land card": what a cost took is said in the past.
        if self.was_taken(objects) {
            return format!("{what} wasn't {noun}");
        }
        format!("{} {noun}", be(&what, self.is_plural(objects), false))
    }
}

/// The counters that `filter` asks whether you put on an object this turn, if it does.
fn counters_put(filter: Filter) -> Option<&'static str> {
    match filter {
        Filter::PutCounterOnThisTurn => Some("a counter"),
        Filter::PutPlusOneCounterOnThisTurn => Some("one or more +1/+1 counters"),
        _ => None,
    }
}
