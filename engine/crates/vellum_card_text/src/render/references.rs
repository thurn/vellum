//! What the expressions of an effect say: which players ([`Players`]), which objects
//! ([`Objects`]), how many ([`Amount`]).

use super::Ctx;
use super::filters::{Kind, zone_name, zone_of};
use super::noted;
use super::words::{list, plural};
use crate::effect::{Amount, CarriedPart, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::index::SpecIx;
use crate::target::TargetKind;
use crate::trigger::Subject;

mod aggregate;
mod carried;
pub(super) mod count_of;
mod counted;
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
            Objects::Those => match (self.those_named, self.plural) {
                (Some(true), _) => "the discarded cards",
                (Some(false), _) => "the discarded card",
                (None, true) if self.flipped_until_loss => "those tokens",
                (None, true) => "them",
                (None, false) => "it",
            }
            .to_owned(),
            Objects::LastOfThose | Objects::CarriedPart(CarriedPart::First) => {
                "that card".to_owned()
            }
            Objects::LookedAt => "the rest".to_owned(),
            Objects::Sacrificed if self.sacrificed_this => self.objects_named(Objects::This),
            Objects::Sacrificed => self.sacrificed_noun(),
            Objects::DestroyedBySpell => "the cards put into a graveyard this way".to_owned(),
            Objects::CounteredSources | Objects::SourcesToCounter => "that permanent".to_owned(),
            // The condition stands before the permanent it is about.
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
            Objects::ExiledThisWay => "cards exiled this way".to_owned(),
            Objects::ExiledForThisCost => "the exiled cards".to_owned(),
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
            // "The creature cards among the top ten cards of your library".
            Objects::Matching(objects, filter) => {
                let kind = Kind::of_matching(*objects);
                let noun = self.noun(filter, kind).plural(kind);
                format!("the {noun} among {}", self.objects(*objects))
            }
            Objects::DiscardedBy(Players::You) => "the card you discarded".to_owned(),
            Objects::DiscardedBy(_) => "the card they discarded".to_owned(),
            Objects::RevealedBy(players) => super::revealed::by(*players).to_owned(),
            Objects::RevealedAsNamed => {
                "each revealed card with the name its player chose".to_owned()
            }
            // What an enchanted Equipment is attached to is named after the condition said so.
            Objects::PutOntoBattlefieldWithThis
            | Objects::AttachedToOf(_)
            | Objects::HostOfTarget(_) => "that creature".to_owned(),
            Objects::AssimilatedWithThis => format!("the Borg assimilated with {}", self.this),
            Objects::Convoked => "each creature that convoked it".to_owned(),
            Objects::BlockedEarlierBy(&blockers) => self.blocked_earlier(blockers),
            Objects::BlockedOrWasBlockedByThisTurn(&of) => self.in_block_this_turn(of),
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
            | Objects::Each
            | Objects::LastOfThose
            | Objects::LookedAt
            | Objects::Sacrificed
            | Objects::DestroyedBySpell
            | Objects::CounteredSources
            | Objects::SourcesToCounter
            | Objects::Tapped
            | Objects::Milled
            | Objects::Discarded
            | Objects::DiscardedBy(_)
            | Objects::ExiledThisWay
            | Objects::ExiledForThisCost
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
            | Objects::Matching(..)
            | Objects::ExceptThose(_)
            | Objects::BlockedEarlierBy(_)
            | Objects::BlockedOrWasBlockedByThisTurn(_)
            | Objects::ExceptThoseOf(..)
            | Objects::PutOntoBattlefieldWithThis
            | Objects::AssimilatedWithThis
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
        if self.says_that_creature(n) {
            return "that creature".to_owned();
        }
        match self.targets.get(n.index()) {
            Some(spec) if spec.kind == TargetKind::Player => "that player".to_owned(),
            Some(spec) if spec.several() => "them".to_owned(),
            _ => "it".to_owned(),
        }
    }

    /// A number as Oracle text says it after "equal to": "3", "X", "the number of creatures
    /// you control", "that spell's mana value".
    #[allow(clippy::too_many_lines, reason = "one arm per amount")]
    pub(super) fn amount(&mut self, amount: Amount) -> String {
        let amount = quantity::one_division(amount);
        if let Some(said) = Self::other_spells(amount) {
            return said;
        }
        if let Some(number) = super::amounts::fixed_product(amount) {
            return number;
        }
        match amount {
            Amount::Fixed(n)
            | Amount::Divided {
                total: crate::DividedTotal::Fixed(n),
                ..
            } => n.to_string(),
            Amount::DividedEvenly { .. } => unreachable!("read as `Divided` above"),
            Amount::X
            | Amount::TriggeringX
            | Amount::Divided {
                total: crate::DividedTotal::X,
                ..
            } => "X".to_owned(),
            Amount::Divided {
                total: crate::DividedTotal::Of(amount),
                ..
            }
            | Amount::OfEach(amount) => self.amount(*amount),
            Amount::ThatMany => self
                .paid_this_way
                .clone()
                .unwrap_or_else(|| "that many".to_owned()),
            Amount::TriggeringTargets => "that many".to_owned(),
            Amount::Carried => match self.ability.and_then(|a| a.trigger()) {
                Some(t)
                    if matches!(
                        t.event,
                        crate::TriggerEvent::Acts(acts)
                            if acts.has(crate::Act::Scry)
                                && acts.within(crate::Acts::of(crate::Act::Scry))
                    ) =>
                {
                    "the number of cards looked at while scrying this way".to_owned()
                }
                Some(t)
                    if matches!(
                        t.event,
                        crate::TriggerEvent::DealtExcessNoncombatDamage
                            | crate::TriggerEvent::DealtExcessDamage
                    ) =>
                {
                    "that excess damage".to_owned()
                }
                Some(t) if t.event == crate::TriggerEvent::ManaAbilityResolves => {
                    format!("the amount of mana {} produced", self.this)
                }
                Some(t) if t.event == crate::TriggerEvent::CombatDamageBatch => {
                    "the amount of damage those creatures dealt to that player".to_owned()
                }
                Some(t) if t.event == crate::TriggerEvent::CombatDamageBatchOrBattle => {
                    "the amount of damage those creatures dealt to that player or battle".to_owned()
                }
                _ => "that amount".to_owned(),
            },
            Amount::CountersPaid if let Some((kind, _)) = self.counters_removed() => {
                format!("the number of {} counters removed this way", kind.name())
            }
            Amount::CountersPaid => "the amount of {E} paid this way".to_owned(),
            Amount::TotalPowerPaid => "the total power of the sacrificed creatures".to_owned(),
            Amount::KeptOnTop => "the number of cards you put on top of your library".to_owned(),
            Amount::DestroyedThisWay => format!(
                "the number of {}s destroyed this way",
                self.destroyed_kind()
            ),
            Amount::TimesResolvedThisTurn => {
                "the number of times this ability has resolved this turn".to_owned()
            }
            Amount::SpellsCastBefore => {
                "the number of other spells cast before it this turn".to_owned()
            }
            Amount::YourInstantsAndSorceriesCastBefore => {
                "the number of other instant and sorcery spells you've cast before it this turn"
                    .to_owned()
            }
            Amount::ModesChosen => "the number of times you chose a mode for that spell".to_owned(),
            Amount::PermanentAndSpellColorsThisTurn => {
                "the number of colors among permanents you control and spells you've cast this turn"
                    .to_owned()
            }
            Amount::ChosenNumber => "the chosen number".to_owned(),
            Amount::TimesReplicated => "the number of times its replicate cost was paid".to_owned(),
            Amount::CrewersThisTurn => "the number of creatures that crewed it this turn".into(),
            Amount::DamageTakenThisTurn(Objects::This) => {
                "the amount of damage dealt to it this turn".into()
            }
            Amount::DamageTakenFromThisTurn { victim, by } => self.damage_taken_from(victim, by),
            Amount::DamageBySourceThisTurn(_) => format!(
                "the amount of damage {} has dealt this turn",
                self.this_word()
            ),
            Amount::AttacksThisTurn(objects) => {
                format!(
                    "the number of times {} attacked this turn",
                    self.objects(objects)
                )
            }
            Amount::DamageDealtByThisToPlayerThisTurn(players) => format!(
                "the amount of damage it has dealt to {} this turn",
                self.player(players)
            ),
            Amount::AsCast(amount) => format!("{} as you cast this spell", self.amount(*amount)),
            // Of a target, which the instruction has just named.
            Amount::DamageTakenThisTurn(_) => "the damage already dealt to it this turn".to_owned(),
            Amount::TimesKicked => "the number of times it was kicked".to_owned(),
            Amount::TimesKickedOf(_) => "the number of times that spell was kicked".to_owned(),
            Amount::SacrificedForSpell => "the number of creatures sacrificed this way".to_owned(),
            Amount::ColorsSpent => "the number of colors of mana spent to cast this spell".into(),
            Amount::ActivationColorsSpent => {
                "the number of colors of mana spent to activate this ability".into()
            }
            Amount::ColorsSpentOf(objects) => format!(
                "the number of colors of mana spent to cast {}",
                self.objects(objects)
            ),
            Amount::ManaSpentOnEntrants => "the amount of mana spent to cast them".into(),
            Amount::ManaSpent(objects) => {
                format!("the amount of mana spent to cast {}", self.objects(objects))
            }
            Amount::ColorSpent(objects, color) => format!(
                "the amount of {} mana spent to cast {}",
                super::words::symbol(color),
                self.objects(objects)
            ),
            Amount::ManaSpentFrom { objects, from } => self.mana_from(objects, from),
            Amount::ManaSpentFromType { objects, from } => format!(
                "the amount of mana from {} spent to cast {}",
                super::words::plural_types(from),
                self.cast_object(objects)
            ),
            // "The amount of {S} spent to cast this spell".
            Amount::SnowManaSpent => "the amount of {S} spent to cast this spell".into(),
            Amount::UpkeepManaSpent(colors) => format!(
                "the amount of {} spent this way",
                count_of::upkeep_color_symbols(colors)
            ),
            Amount::ThoseOf(players) => {
                let who = self.player(players);
                format!("the number of them {who} controlled")
            }
            // Every hand at once is said as a total.
            Amount::Count(Objects::InZoneOf {
                zone: Zone::Hand,
                players,
                filter: Filter::Any,
            }) if **players == Players::EachPlayer => {
                "the total number of cards in all players' hands".to_owned()
            }
            Amount::DestroyedMatching(&filter) => {
                let (those, whose) = self.kind_that_left(filter, true);
                format!("the number of {those}{whose} destroyed this way")
            }
            Amount::PowerExiledMatching(&filter) => {
                let (those, whose) = self.kind_that_left(filter, true);
                format!("the total power of {those}{whose} exiled this way")
            }
            Amount::NontokensExiledThisWay => {
                "the number of nontoken permanents exiled this way".to_owned()
            }
            Amount::Votes(option) => format!("the number of {}s", self.vote_for(option)),
            Amount::Most(Players::EachPlayer, &Amount::DiscardedThisWayBy(Players::You)) => {
                "the greatest number of cards a player discarded this way".to_owned()
            }
            Amount::DiscardedThisWayBy(players) => {
                let who = self.player(players);
                format!("the number of cards {who} discarded this way")
            }
            Amount::LifePaidThisWayBy(players) => {
                let who = self.player(players);
                format!("the amount of life {who} paid this way")
            }
            Amount::ShuffledFor(players) => {
                let who = self.player(players);
                format!(
                    "the number of cards and permanents {who} shuffled into their library this way"
                )
            }
            Amount::Count(objects) => format!("the number of {}", self.tallied(*objects)),
            Amount::Devoured(objects) => {
                format!("the number of creatures {} devoured", self.objects(objects))
            }
            Amount::DevouredMatching(objects, &filter) => self.devoured_matching(objects, filter),
            Amount::TimesMutated(_) => format!("the number of times {} has mutated", self.this),
            Amount::WereAttached(&filter) => self.number_attached(filter),
            // Counted as it left the battlefield, in the words of a count.
            Amount::WerePermanents(&filter) => {
                let counted = Objects::All {
                    zone: crate::Zone::Battlefield,
                    filter,
                };
                format!("the number of {}", self.tallied(counted))
            }
            Amount::BushidoPoints(&objects) => {
                format!(
                    "the number of points of bushido {} has",
                    self.objects(objects)
                )
            }
            Amount::PlayersAttacked => {
                "the number of opponents you attacked with a creature this combat".to_owned()
            }
            Amount::Times(2, amount) => format!("twice {}", self.amount(*amount)),
            Amount::Times(n, amount) => format!("{n} times {}", self.amount(*amount)),
            // The number leads what a cost took: "2 plus the sacrificed permanent's mana value".
            Amount::Plus(n, amount @ Amount::ManaValue(Objects::Paid(_))) => {
                format!("{n} plus {}", self.amount(*amount))
            }
            Amount::Plus(n, amount) => format!("{} plus {n}", self.amount(*amount)),
            Amount::Difference(
                &Amount::Fixed(n),
                &Amount::Most(Players::EachPlayer, &Amount::Life(Players::You)),
            ) => format!("{n} minus the highest life total among players"),
            Amount::Difference(
                &Amount::Life(Players::You),
                &Amount::Most(Players::EachOpponent, &Amount::Life(Players::You)),
            ) => {
                "your life total minus the life total of an opponent with the most life".to_owned()
            }
            // The "if" before it has said both numbers.
            // "The number of cards you've drawn this turn minus one".
            Amount::Difference(tally @ Amount::Tally(..), &Amount::Fixed(n)) => {
                format!("{} minus {}", self.amount(*tally), super::words::number(n))
            }
            // "... where X is the number of cards in their hand minus 4": X has nothing before
            // it to be the difference of.
            Amount::Difference(more, &Amount::Fixed(n)) if self.where_x => {
                format!("{} minus {n}", self.amount(*more))
            }
            Amount::Difference(more, less) if self.where_x => {
                format!("{} minus {}", self.amount(*more), self.amount(*less))
            }
            Amount::Difference(..) => "the difference".to_owned(),
            Amount::AbsoluteDifference(a, b) => self.difference_between(*a, *b),
            Amount::Sum(a, b) if a == b => format!("twice {}", self.amount(*a)),
            Amount::Sum(a, b) => match self.moves_from_either(*a, *b) {
                Some(moved) => moved,
                None => format!("{} plus {}", self.amount(*a), self.amount(*b)),
            },
            Amount::DividedBy { of, by } => self.divided_amount(*of, by),
            Amount::Half { of, round_up } => self.half(*of, round_up),
            Amount::Fraction {
                of,
                divisor,
                round_up,
            } => self.fraction(*of, divisor, round_up),
            Amount::Greatest(stat, objects) => self.greatest(stat, *objects),
            Amount::Least(stat, objects) => self.least(stat, *objects),
            Amount::Distinct(quality, objects) => self.distinct(quality, *objects),
            Amount::UnlockedDoors(objects) => format!(
                "the number of unlocked doors among {}",
                self.counted_objects(*objects)
            ),
            Amount::AbilitiesAmong(listed, objects) => self.abilities_among(listed, *objects),
            Amount::GreatestSharingCreatureType(objects) => {
                self.greatest_sharing_creature_type(*objects)
            }
            Amount::ExcessDamage(_) => "the excess damage dealt this way".to_owned(),
            Amount::UnspentMana(players) => {
                format!("the amount of unspent mana {} has", self.player(players))
            }
            Amount::UnspentManaOf(players, color) => self.unspent_of(players, color),
            Amount::Party(players) => {
                format!(
                    "the number of creatures in {} party",
                    self.possessive(players)
                )
            }
            Amount::Power(objects @ Objects::Target(n)) if self.named_graveyard_card(n) => {
                format!("{} power", self.naming(objects, "that card's".to_owned()))
            }
            // "The power of the chosen creature or card" (Close Encounter).
            Amount::Power(Objects::Paid(action @ crate::CostAction::Choose)) => {
                format!("the power of {}", self.paid_noun(action))
            }
            Amount::Power(objects @ (Objects::All { .. } | Objects::ExiledWithThis)) => {
                format!("the total power of {}", self.counted_objects(objects))
            }
            // "The exiled creature card's power".
            Amount::Power(Objects::Matching(&Objects::ExiledWithThis, filter)) => {
                format!("{} power", self.exiled_card_that_is(filter))
            }
            Amount::Toughness(Objects::Matching(&Objects::ExiledWithThis, filter)) => {
                format!("{} toughness", self.exiled_card_that_is(filter))
            }
            Amount::Toughness(objects @ (Objects::All { .. } | Objects::ExiledWithThis)) => {
                format!("the total toughness of {}", self.counted_objects(objects))
            }
            Amount::Power(objects) => self.power_of(objects),
            Amount::BasePower(objects) => {
                format!("{} base power", self.objects_possessive(objects))
            }
            Amount::Toughness(objects) => {
                format!("{} toughness", self.objects_possessive(objects))
            }
            // After naming one target card in a graveyard, Oracle says "that card's mana value".
            Amount::ManaValue(objects @ Objects::Target(n)) if self.named_graveyard_card(n) => {
                format!(
                    "{} mana value",
                    self.naming(objects, "that card's".to_owned())
                )
            }
            // "The total mana value of other permanents you control", "the total mana value of
            // cards you own in exile".
            Amount::ManaValue(
                objects @ (Objects::Other(Objects::All { .. }) | Objects::All { .. }),
            ) => {
                format!("the total mana value of {}", self.counted_objects(objects))
            }
            // Right after a discard, "its" would read as the object acting: "That player
            // loses life equal to the discarded card's mana value".
            Amount::ManaValue(Objects::Those) if self.discarded == Some(false) => {
                self.discarded_mana_value()
            }
            // "If it's a creature card, you lose life equal to its mana value."
            Amount::ManaValue(Objects::ExiledWithThis) if self.searches_into_exile() => {
                "its mana value".to_owned()
            }
            Amount::ManaValue(Objects::ExiledWithThis) if self.exiles_one_card() => {
                "the exiled card's mana value".to_owned()
            }
            // A craft card's ability, after the card that was exiled to craft it.
            Amount::ManaValue(Objects::ExiledWithThis) if self.crafted => {
                "the mana value of the exiled card used to craft it".to_owned()
            }
            Amount::ManaValue(Objects::Paid(crate::CostAction::Discard)) if self.discards_x() => {
                "the total mana value of the discarded cards".to_owned()
            }
            Amount::ManaValue(objects) => {
                format!("{} mana value", self.objects_possessive(objects))
            }
            Amount::ColorsOf(objects) => {
                format!("the number of colors of {}", self.objects(objects))
            }
            Amount::ChosenColorsOf(objects) => {
                format!(
                    "the number of the chosen colors {} is",
                    self.objects(objects)
                )
            }
            Amount::TotalToxic(objects) => {
                format!("{} total toxic value", self.objects_possessive(objects))
            }
            Amount::CreatureTypesOf(objects) => {
                format!("the number of creature types of {}", self.objects(objects))
            }
            Amount::AtMost(most, of) => {
                format!("{}, to a maximum of {most}", self.amount(*of))
            }
            // Of several permanents, "the number of +1/+1 counters on lands you control".
            Amount::Counters(objects @ (Objects::All { .. } | Objects::InZoneOf { .. }), kind) => {
                format!(
                    "the number of {} counters on {}",
                    kind.name(),
                    self.counted_objects(objects)
                )
            }
            // "Remove all charge counters from this artifact: it deals damage equal to the
            // number of charge counters on it": the object the sentence has named is "it".
            Amount::Counters(objects, kind) => {
                let on = if objects == Objects::This && self.this_named.get() {
                    self.naming(objects, "it".to_owned())
                } else {
                    self.objects(objects)
                };
                format!("the number of {} counters on {on}", kind.name())
            }
            // "The number of counters among creatures you control".
            Amount::AllCounters(objects @ (Objects::All { .. } | Objects::InZoneOf { .. })) => {
                format!(
                    "the number of counters among {}",
                    self.counted_objects(*objects)
                )
            }
            Amount::AllCounters(objects) => {
                format!("the number of counters on {}", self.objects(*objects))
            }
            Amount::PlayerCounters(players, kind) => {
                format!(
                    "the number of {} {} counters",
                    self.possessive(players),
                    kind.name()
                )
            }
            Amount::Life(players) => format!("{} life total", self.possessive(players)),
            Amount::Speed(_) | Amount::CompletedDungeonsDistinct(_) => self.marked(amount),
            Amount::PlayerCount(players) => self.player_count(players),
            Amount::PlayersLost => "the number of players who have lost the game".to_owned(),
            Amount::NotedLifeTotal(objects) => {
                format!("the last noted life total for {}", self.objects(objects))
            }
            Amount::CommanderCasts(players) => {
                format!("the number of times {}", self.has_cast_commander(players))
            }
            Amount::GreatestCommanderManaValue(players) => format!(
                "the greatest mana value among {} commanders",
                self.possessive(players)
            ),
            Amount::CastsOfCommander(_) => {
                "the number of times it's been cast from the command zone this game".to_owned()
            }
            Amount::IdentityColors(players) => format!(
                "the number of colors in {} commanders' color identity",
                self.possessive(players)
            ),
            Amount::StartingLife(players) => {
                format!("{} starting life total", self.possessive(players))
            }
            Amount::Tally(players, tally, span) => self.tally_amount(players, tally, span),
            Amount::Most(players, inner) | Amount::Fewest(players, inner) => {
                self.among_players(amount, players, *inner)
            }
            Amount::PlayersWho(Players::EachOpponent, crate::Condition::All([])) => {
                "the number of opponents you have".to_owned()
            }
            Amount::PlayersWithMore(players, amount) => {
                let (_, plural) = self.players_with_more(players, *amount);
                format!("the number of {plural}")
            }
            Amount::PlayersWho(players, condition) => {
                let (_, plural) = self.players_who(players, *condition);
                format!("the number of {plural}")
            }
            Amount::Devotion { players, colors } => self.devotion(players, colors),
            Amount::ManaSymbols { objects, colors } => self.mana_symbols(objects, colors),
            Amount::If { .. } => self.amount_if(amount),
        }
    }
}
