//! What the expressions of an effect say: which players ([`Players`]), which objects
//! ([`Objects`]), how many ([`Amount`]).

use super::filters::{Kind, zone_name, zone_of};
use super::words::{counted, list};
use super::{Attached, Ctx};
use crate::characteristics::Types;
use crate::effect::{Amount, Objects, Players, Span, Tally};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::index::SpecIx;
use crate::target::TargetKind;
use crate::trigger::{Subject, TriggerEvent};

mod aggregate;
mod counted;
mod one;
mod players;
mod quantity;
mod triggered;
mod zones;

pub(super) use aggregate::with_different;

impl Ctx {
    /// The `n`th target: its phrase the first time it is said, `None` after.
    pub(super) fn target(&mut self, n: SpecIx) -> Option<String> {
        let spec = *self.targets.get(n.index())?;
        let said = self.mentioned.get_mut(n.index())?;
        if *said {
            return None;
        }
        *said = true;
        Some(self.target_phrase(spec))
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
        match objects {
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
                (None, true) => "them",
                (None, false) => "it",
            }
            .to_owned(),
            Objects::LastOfThose => "that card".to_owned(),
            Objects::Sacrificed => self.sacrificed_noun(),
            Objects::DestroyedBySpell => "the cards put into a graveyard this way".to_owned(),
            // "For each of those cards, pay 4 life or put the card on top of your library."
            Objects::Each => self
                .each
                .as_ref()
                .map_or("the card", |each| each.reference)
                .to_owned(),
            Objects::TriggeredOn => self.triggered_on(),
            Objects::TriggeredOnIn(zone) => self.triggered_on_in(zone),
            Objects::ThisIn(_) => "this card".to_owned(),
            // The granting card names itself (see CR 201.5a).
            Objects::Granter => self.name.clone(),
            Objects::ExiledWithThis => format!("the cards exiled with {}", self.this),
            // Soulbond's "each of those creatures": the creature and the one it is paired with.
            Objects::Pair => "each of those creatures".to_owned(),
            // "This card and target land card".
            Objects::And(one, other) => {
                format!("{} and {}", self.objects(*one), self.objects(*other))
            }
            Objects::LibraryTop { players, count } => self.top_cards(*players, *count),
            Objects::ExceptThose(&Objects::ExiledWithThis) => {
                format!("other cards exiled with {}", self.this)
            }
            Objects::ExceptThose(&Objects::Other(&Objects::All { zone, filter })) => {
                self.others_but_chosen(zone, filter)
            }
            Objects::ExceptThose(objects) => {
                format!("{} other than those", self.objects(*objects))
            }
            // "The creature cards among the top ten cards of your library".
            Objects::Matching(objects, filter) => {
                let kind = Kind::of_matching(*objects);
                let noun = self.noun(filter, kind).plural(kind);
                format!("the {noun} among {}", self.objects(*objects))
            }
            Objects::RevealedBy(players) => super::revealed::by(*players).to_owned(),
            Objects::PutOntoBattlefieldWithThis => "that creature".to_owned(),
            Objects::Convoked => "each creature that convoked it".to_owned(),
            Objects::WasAttachedToThis(&filter) => {
                let noun = self
                    .noun(filter, Kind::Permanent)
                    .indefinite(Kind::Permanent);
                let this = self.objects(Objects::This);
                format!("{noun} that was attached to {this}")
            }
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
                self.all_objects(zone, filter)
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

    /// How a carried object is named once the carried tokens are known: "it", "them",
    /// "that creature" or "that card".
    fn carried_reference(&self) -> String {
        // "Exile those tokens when this creature leaves the battlefield."
        let leaves = (self.trigger).is_some_and(|trigger| trigger.event == TriggerEvent::Leaves);
        match self.carried_tokens_plural {
            Some(false) if leaves => "that token",
            Some(true) if leaves => "those tokens",
            Some(false) if self.carried_the_tokens => "the token",
            Some(true) if self.carried_the_tokens => "the tokens",
            Some(false) => "it",
            Some(true) => "them",
            None if self.carried_exiled => "the exiled cards",
            None if self.carried_milled => "those creatures",
            None if self.carried_noun() == "creature" => "that creature",
            None => "that card",
        }
        .to_owned()
    }

    /// Objects as they are counted: "creatures you control", "cards in your graveyard".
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
                let noun = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
                format!("{noun} {}", self.controls(*players, true))
            }
            Objects::InZoneOf {
                zone,
                players,
                filter,
            } => {
                let noun = self.noun(filter, Kind::Card(None));
                let cards = noun.every(Kind::Card(None), true);
                // "Enchantment cards in all graveyards".
                if *players == Players::EachPlayer {
                    format!("{cards} in all {}s", zone_name(zone))
                } else {
                    let owner = self.possessive(*players);
                    format!("{cards} in {owner} {}", zone_name(zone))
                }
            }
            Objects::Other(&Objects::All { zone, filter }) => {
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
            | Objects::Sacrificed
            | Objects::DestroyedBySpell
            | Objects::TriggeredOn
            | Objects::TriggeredOnIn(_)
            | Objects::ThisIn(_)
            | Objects::Granter
            | Objects::ExiledWithThis
            | Objects::Pair
            | Objects::And(..)
            | Objects::RevealedBy(_)
            | Objects::LibraryTop { .. }
            | Objects::Matching(..)
            | Objects::ExceptThose(_)
            | Objects::PutOntoBattlefieldWithThis
            | Objects::Convoked
            | Objects::WasAttachedToThis(_)
            | Objects::Carried
            | Objects::CarriedYouControl
            | Objects::CardsIn { .. }
            | Objects::Everywhere(_)
            | Objects::Paid(_)
            | Objects::Other(_)) => self.objects(other),
        }
    }

    /// Whose they are: "its", "this creature's", "target creature's".
    pub(super) fn objects_possessive(&mut self, objects: Objects) -> String {
        match objects {
            Objects::Those if self.revealed_card => "that card's".to_owned(),
            Objects::Those => if self.plural { "their" } else { "its" }.to_owned(),
            Objects::TriggeredOn
                if self.trigger.is_some_and(|trigger| {
                    matches!(
                        trigger.event,
                        TriggerEvent::BecomesTargetOfSpell
                            | TriggerEvent::Casts
                            | TriggerEvent::CastsFrom(_)
                            | TriggerEvent::PlaysFrom { lands: false, .. }
                    )
                }) =>
            {
                "that spell's".to_owned()
            }
            Objects::TriggeredOn
                if self.trigger.is_some_and(|trigger| {
                    matches!(trigger.event, TriggerEvent::BecomesTargetOfSpellOrAbility)
                }) =>
            {
                "that spell or ability's".to_owned()
            }
            // "That creature's controller loses 2 life": the opposing creature of a block, or
            // "another creature" that entered.
            Objects::TriggeredOn
                if self.trigger.is_some_and(|trigger| {
                    matches!(
                        trigger.event,
                        TriggerEvent::BecomesBlocked { by: Some(_) }
                            | TriggerEvent::BlocksOrBecomesBlocked { .. }
                    ) || matches!(
                        (trigger.event, trigger.subject),
                        (TriggerEvent::Dies, Subject::A(filter)) if mentions_owner(filter)
                    ) || matches!(
                        (trigger.event, trigger.subject),
                        (
                            TriggerEvent::Enters | TriggerEvent::Dies,
                            Subject::Another(_) | Subject::ThisOr(_)
                        )
                    ) || matches!(
                        (trigger.event, trigger.subject),
                        (TriggerEvent::Enters, Subject::Another(Filter::Types(types)))
                            if types == Types::CREATURE
                    )
                }) =>
            {
                "that creature's".to_owned()
            }
            Objects::Paid(action) => format!("{}'s", self.paid_noun(action)),
            // "That Vehicle's": the Vehicle or Mount a creature crewed or saddled.
            Objects::TriggeredOn if let Some(its) = super::acts::act_possessive(self.trigger) => {
                its
            }
            Objects::TriggeredOn | Objects::TriggeredOnIn(_) => "its".to_owned(),
            Objects::This if self.this_possessive_is_its() => "its".to_owned(),
            Objects::Target(n)
                if let Some((target, name)) = &self.named_condition_target
                    && n == *target =>
            {
                format!("{name}'s")
            }
            Objects::Target(n) => match self.target(n) {
                Some(phrase) => format!("{phrase}'s"),
                None if self.target_is_plural(n) => "their".to_owned(),
                None => "its".to_owned(),
            },
            other @ (Objects::This
            | Objects::AttachedTo
            | Objects::Each
            | Objects::LastOfThose
            | Objects::ThisIn(_)
            | Objects::Granter
            | Objects::Sacrificed
            | Objects::DestroyedBySpell
            | Objects::ExiledWithThis
            | Objects::Pair
            | Objects::And(..)
            | Objects::LibraryTop { .. }
            | Objects::Matching(..)
            | Objects::ExceptThose(_)
            | Objects::PutOntoBattlefieldWithThis
            | Objects::Convoked
            | Objects::WasAttachedToThis(_)
            | Objects::RevealedBy(_)
            | Objects::DrawnThisTurn(_)
            | Objects::Carried
            | Objects::CarriedYouControl
            | Objects::All { .. }
            | Objects::InZoneOf { .. }
            | Objects::CardsIn { .. }
            | Objects::Everywhere(_)
            | Objects::Other(_)) => format!("{}'s", self.objects(other)),
        }
    }

    /// Whether the objects may be several, so a verb about them is plural.
    pub(super) fn is_plural(&self, objects: Objects) -> bool {
        match objects {
            Objects::Target(n) => self.target_is_plural(n),
            Objects::Those => self.plural,
            Objects::Carried if self.carried_exiled || self.carried_milled => true,
            Objects::All { .. }
            | Objects::InZoneOf { .. }
            | Objects::CardsIn { .. }
            | Objects::ExiledWithThis
            | Objects::DestroyedBySpell
            | Objects::RevealedBy(_)
            | Objects::DrawnThisTurn(_)
            | Objects::Matching(..)
            | Objects::And(..)
            | Objects::ExceptThose(_) => true,
            Objects::LibraryTop { count, .. } => *count != Amount::Fixed(1),
            // "Each nonland card in your graveyard has": one at a time.
            Objects::Everywhere(filter) => zone_of(filter).is_none(),
            // "Each other creature is" and "each of those creatures gets": one at a time.
            Objects::PutOntoBattlefieldWithThis
            | Objects::Pair
            | Objects::Convoked
            | Objects::WasAttachedToThis(_)
            | Objects::Each
            | Objects::This
            | Objects::AttachedTo
            | Objects::LastOfThose
            | Objects::Sacrificed
            | Objects::TriggeredOn
            | Objects::TriggeredOnIn(_)
            | Objects::ThisIn(_)
            | Objects::Granter
            | Objects::Carried
            | Objects::CarriedYouControl
            | Objects::Paid(_)
            | Objects::Other(_) => false,
        }
    }

    /// The object the ability is on, or "it" when the preceding text identifies it.
    pub(super) fn this_word(&self) -> String {
        let it_next = self.it_next.replace(false);
        self.this_named.set(true);
        if self.this_is_it || it_next {
            "it".to_owned()
        } else {
            self.this.clone()
        }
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

    /// "Enchanted creature", "equipped creature"
    /// ([CR 303.4b](https://yawgatog.com/resources/magic-rules/#R3034b)): "The object or
    /// player an Aura is attached to is called enchanted."
    pub(super) fn attached_to(&self) -> String {
        if let Some(noun) = &self.attached_said {
            return format!("that {noun}");
        }
        match self.attached {
            Attached::Aura { noun, .. } => {
                if let Some(crate::Filter::SubtypeWord(word)) = self
                    .face
                    .and_then(crate::Face::enchant_spec)
                    .map(|spec| spec.filter)
                {
                    let subtype = word.read(&self.words);
                    if crate::BasicLandTypes::of_subtype(subtype).is_some() {
                        return format!("enchanted {}", subtype.name());
                    }
                }
                format!("enchanted {noun}")
            }
            Attached::Equipment => "equipped creature".to_owned(),
            Attached::Neither => "the permanent it's attached to".to_owned(),
        }
    }

    pub(super) fn mana_value_above(&mut self, amount: Amount) -> String {
        if let Amount::Fixed(n) = amount {
            format!("with mana value {} or greater", u16::from(n) + 1)
        } else {
            format!("with mana value greater than {}", self.amount(amount))
        }
    }

    /// A number as Oracle text says it after "equal to": "3", "X", "the number of creatures
    /// you control", "that spell's mana value".
    #[allow(clippy::too_many_lines, reason = "one arm per amount")]
    pub(super) fn amount(&mut self, amount: Amount) -> String {
        match amount {
            Amount::Fixed(n)
            | Amount::Divided {
                total: crate::DividedTotal::Fixed(n),
                ..
            } => n.to_string(),
            Amount::X
            | Amount::Divided {
                total: crate::DividedTotal::X,
                ..
            } => "X".to_owned(),
            Amount::Divided {
                total: crate::DividedTotal::Of(amount),
                ..
            } => self.amount(*amount),
            Amount::ThatMany => self
                .paid_this_way
                .clone()
                .unwrap_or_else(|| "that many".to_owned()),
            Amount::Carried => "that amount".to_owned(),
            Amount::TimesResolvedThisTurn => {
                "the number of times this ability has resolved this turn".to_owned()
            }
            Amount::SpellsCastBefore => {
                "the number of other spells cast before it this turn".to_owned()
            }
            Amount::TimesReplicated => "the number of times its replicate cost was paid".to_owned(),
            Amount::TimesKicked => "the number of times it was kicked".to_owned(),
            Amount::ColorsSpent => "the number of colors of mana spent to cast this spell".into(),
            Amount::ManaSpent(objects) => {
                format!("the amount of mana spent to cast {}", self.objects(objects))
            }
            Amount::ThoseOf(players) => {
                let who = self.player(players);
                format!("the number of them {who} controlled")
            }
            Amount::Count(objects) => format!("the number of {}", self.counted_objects(*objects)),
            Amount::Devoured(objects) => {
                format!("the number of creatures {} devoured", self.objects(objects))
            }
            Amount::Blockers { of, beyond } => {
                format!("the number of creatures {}", self.blocking(of, beyond))
            }
            Amount::PlayersAttacked => {
                "the number of opponents you attacked with a creature this combat".to_owned()
            }
            Amount::Times(2, amount) => format!("twice {}", self.amount(*amount)),
            Amount::Times(n, amount) => format!("{n} times {}", self.amount(*amount)),
            // What a cost took is a long phrase, so Oracle text leads with the number: "2 plus the
            // sacrificed permanent's mana value".
            Amount::Plus(n, amount @ Amount::ManaValue(Objects::Paid(_))) => {
                format!("{n} plus {}", self.amount(*amount))
            }
            Amount::Plus(n, amount) => format!("{} plus {n}", self.amount(*amount)),
            // The "if" before it has said both numbers.
            Amount::Difference(..) => "the difference".to_owned(),
            Amount::Sum(a, b) => format!("{} plus {}", self.amount(*a), self.amount(*b)),
            Amount::DividedBy { of, by } => self.divided_amount(*of, by),
            Amount::Half { of, round_up } => self.half(*of, round_up),
            Amount::Greatest(stat, objects) => self.greatest(stat, *objects),
            Amount::Distinct(quality, objects) => self.distinct(quality, *objects),
            Amount::GreatestSharingCreatureType(objects) => {
                self.greatest_sharing_creature_type(*objects)
            }
            Amount::ExcessDamage(_) => "the excess damage dealt this way".to_owned(),
            Amount::UnspentMana(players) => {
                format!("the amount of unspent mana {} has", self.player(players))
            }
            Amount::Party(players) => {
                format!(
                    "the number of creatures in {} party",
                    self.possessive(players)
                )
            }
            Amount::Power(Objects::Target(n)) if self.named_graveyard_card(n) => {
                "that card's power".to_owned()
            }
            // "The power of the chosen creature or card" (Close Encounter).
            Amount::Power(Objects::Paid(action @ crate::CostAction::Choose)) => {
                format!("the power of {}", self.paid_noun(action))
            }
            Amount::Power(objects @ Objects::All { .. }) => {
                format!("the total power of {}", self.counted_objects(objects))
            }
            Amount::Toughness(objects @ Objects::All { .. }) => {
                format!("the total toughness of {}", self.counted_objects(objects))
            }
            Amount::Power(objects) => format!("{} power", self.objects_possessive(objects)),
            Amount::Toughness(objects) => {
                format!("{} toughness", self.objects_possessive(objects))
            }
            // After naming one target card in a graveyard, Oracle says "that card's mana value".
            Amount::ManaValue(Objects::Target(n)) if self.named_graveyard_card(n) => {
                "that card's mana value".to_owned()
            }
            // "The total mana value of other permanents you control".
            Amount::ManaValue(objects @ Objects::Other(Objects::All { .. })) => {
                format!("the total mana value of {}", self.counted_objects(objects))
            }
            // Right after a discard, "its" would read as the object acting: "That player
            // loses life equal to the discarded card's mana value".
            Amount::ManaValue(Objects::Those) if self.discarded == Some(false) => {
                "the discarded card's mana value".to_owned()
            }
            Amount::ManaValue(objects) => {
                format!("{} mana value", self.objects_possessive(objects))
            }
            Amount::ColorsOf(objects) => {
                format!("the number of colors of {}", self.objects(objects))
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
                    "it".to_owned()
                } else {
                    self.objects(objects)
                };
                format!("the number of {} counters on {on}", kind.name())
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
            Amount::Speed(players) => format!("{} speed", self.possessive(players)),
            Amount::StartingLife(players) => {
                format!("{} starting life total", self.possessive(players))
            }
            Amount::Tally(players, tally, span) => self.tally_amount(players, tally, span),
            Amount::Most(players, inner) | Amount::Fewest(players, inner) => {
                self.among_players(amount, players, *inner)
            }
            Amount::PlayersWho(players, condition) => {
                let (_, plural) = self.players_who(players, *condition);
                format!("the number of {plural}")
            }
            Amount::Devotion { players, colors } => self.devotion(players, colors),
            Amount::If { .. } => self.amount_if(amount),
        }
    }

    /// Whether the target is one card in a graveyard that the text has named, so that it is
    /// "that card" next.
    fn named_graveyard_card(&self, n: crate::SpecIx) -> bool {
        self.mentioned.get(n.index()) == Some(&true)
            && self
                .targets
                .get(n.index())
                .is_some_and(|spec| spec.kind == TargetKind::GraveyardCard && !spec.several())
    }

    /// A number of things: "a card", "two cards", "X cards", "that many cards", "a card for
    /// each creature you control".
    #[allow(clippy::too_many_lines, reason = "one arm per amount")]
    pub(super) fn count_of(&mut self, amount: Amount, singular: &str, plural: &str) -> String {
        if self.says_x(amount) {
            return format!("X {plural}");
        }
        match amount {
            Amount::Fixed(n)
            | Amount::Divided {
                total: crate::DividedTotal::Fixed(n),
                ..
            } => counted(n, singular, plural),
            Amount::X
            | Amount::Divided {
                total: crate::DividedTotal::X | crate::DividedTotal::Of(_),
                ..
            } => format!("X {plural}"),
            // The trigger's amount, "that many": Light of Promise's "put that many +1/+1
            // counters on this creature" after "whenever you gain life".
            Amount::ThatMany | Amount::Carried => format!("that many {plural}"),
            Amount::Plus(n, Amount::ThatMany) => {
                format!("that many {plural} plus {}", super::words::number(n))
            }
            Amount::ThoseOf(players) => {
                let who = match players {
                    Players::ThatPlayer => "they".to_owned(),
                    other @ (Players::You
                    | Players::EachOpponent
                    | Players::EachPlayer
                    | Players::Target(_)
                    | Players::ControllerOf(_)
                    | Players::OwnerOf(_)
                    | Players::Enchanted
                    | Players::DefendingPlayer
                    | Players::GiftRecipient
                    | Players::Chosen
                    | Players::MostLife
                    | Players::SubgameNonwinners
                    | Players::Unable
                    | Players::EachOther(_)) => {
                        if self.subject == Some(other) {
                            "they".to_owned()
                        } else {
                            self.player(other)
                        }
                    }
                };
                format!(
                    "{} for each of those permanents {who} controlled",
                    super::words::with_article(singular)
                )
            }
            Amount::Count(objects) => format!(
                "{} for each {}",
                super::words::with_article(singular),
                self.one_of_counted(*objects)
            ),
            // "Create two 1/1 green Saproling creature tokens for each card of the chosen type
            // revealed this way."
            Amount::Times(n, Amount::Count(objects)) => format!(
                "{} for each {}",
                counted(n, singular, plural),
                self.one_of_counted(**objects)
            ),
            // "For each creature blocking it beyond the first" (rampage's count).
            Amount::Blockers { of, beyond } => format!(
                "{} for each creature {}",
                super::words::with_article(singular),
                self.blocking(of, beyond)
            ),
            Amount::PlayersAttacked => format!(
                "{} for each opponent you attacked with a creature this combat",
                super::words::with_article(singular),
            ),
            // Skullmulcher's "draw a card for each creature it devoured".
            Amount::Devoured(objects) => format!(
                "{} for each creature {} devoured",
                super::words::with_article(singular),
                self.objects(objects)
            ),
            // "Draw a card for each card you've discarded this turn."
            Amount::Tally(Players::You, Tally::CardsDiscarded, Span::ThisTurn) => format!(
                "{} for each card you've discarded this turn",
                super::words::with_article(singular)
            ),
            // Season of Loss's "Draw a card for each creature that died under your control this
            // turn."
            Amount::Tally(Players::You, Tally::CreaturesDied, Span::ThisTurn) => format!(
                "{} for each creature that died under your control this turn",
                super::words::with_article(singular)
            ),
            Amount::PlayersWho(players, condition) => format!(
                "{} for each {}",
                super::words::with_article(singular),
                self.players_who(players, *condition).0
            ),
            Amount::TimesKicked => format!(
                "{} for each time it was kicked",
                super::words::with_article(singular)
            ),
            // Fungal Sprouting's "create X 1/1 green Saproling creature tokens, where X is the
            // greatest power among creatures you control".
            // "Draw cards equal to the greatest mana value among permanents you control".
            other @ Amount::Greatest(..) if singular == "card" => {
                format!("{plural} equal to {}", self.amount(other))
            }
            other @ (Amount::Greatest(..)
            | Amount::Distinct(..)
            | Amount::ExcessDamage(_)
            | Amount::UnspentMana(_)
            | Amount::GreatestSharingCreatureType(_)) => {
                format!("X {plural}, where X is {}", self.amount(other))
            }
            // "Draw cards equal to the difference".
            Amount::Difference(..) => format!("{plural} equal to {}", self.amount(amount)),
            // "+1/+1 for each of its colors".
            Amount::Times(n, Amount::ColorsOf(objects)) => format!(
                "{} for each of {} colors",
                counted(n, singular, plural),
                self.objects_possessive(*objects)
            ),
            Amount::Half {
                of: Amount::X,
                round_up,
            } => {
                let direction = if round_up { "up" } else { "down" };
                format!(
                    "half {} {plural}, rounded {direction}",
                    self.amount(Amount::X)
                )
            }
            other @ (Amount::Times(..)
            | Amount::DividedBy { .. }
            | Amount::Half { .. }
            | Amount::Plus(..)
            | Amount::Sum(..)
            | Amount::Party(_)
            | Amount::Power(_)
            | Amount::Toughness(_)
            | Amount::ManaValue(_)
            | Amount::ColorsOf(_)
            | Amount::CreatureTypesOf(_)
            | Amount::AtMost(..)
            | Amount::Counters(..)
            | Amount::AllCounters(_)
            | Amount::PlayerCounters(..)
            | Amount::Life(_)
            | Amount::Most(..)
            | Amount::Fewest(..)
            | Amount::Devotion { .. }
            | Amount::If { .. }
            | Amount::Speed(_)
            | Amount::StartingLife(_)
            | Amount::Tally(..)
            | Amount::TimesResolvedThisTurn
            | Amount::SpellsCastBefore
            | Amount::TimesReplicated
            | Amount::ColorsSpent
            | Amount::ManaSpent(_)) => {
                // "Draw cards equal to its power", "mills cards equal to ...'s toughness",
                // but "draw a number of cards equal to the number of ...".
                let of_one_object = matches!(
                    other,
                    Amount::Power(_) | Amount::Toughness(_) | Amount::ManaValue(_)
                );
                let lead = if singular == "card" && of_one_object {
                    ""
                } else {
                    "a number of "
                };
                format!("{lead}{plural} equal to {}", self.amount(other))
            }
        }
    }
}

/// Whether the filter says whose zone a card is in, so the zone is said with it.
pub(super) fn mentions_owner(filter: Filter) -> bool {
    if let Filter::Whose(_) = filter {
        true
    } else if let Filter::All(filters) = filter {
        filters.iter().any(|&f| mentions_owner(f))
    } else {
        false
    }
}
