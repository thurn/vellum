//! Templates for instructions that move objects between zones by naming where they go: into
//! a library, onto the battlefield, and whose zone that is (CR 400.3).

use super::cast_offer::FOUND_CARD;
use super::filters::Kind;
use super::references::mentions_owner;
use super::words::{number, ordinal, plural, with_article, zone_name};
use super::zone_moves::put_there;
use super::{Ctx, EachObject};
use crate::Types;
use crate::effect::{
    Amount, Attacking, Defenders, Effect, ExileMatch, LibraryPosition, Objects, Players, PutOnto,
};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::trigger::TriggerEvent;

mod blessed;
mod dig;
mod linked_exile;
mod put;
mod returned;
mod taking;

impl Ctx {
    /// "Shuffle your library" and "Target player shuffles": what is shuffled alone names your
    /// library, and another player needs none.
    pub(super) fn shuffle_clause(&mut self, player: Players) -> String {
        let alone = self.ability.is_some_and(|ability| {
            matches!(
                ability.body(),
                crate::ability::Behavior::Data(Effect::Shuffle { .. })
            )
        });
        self.clause(player, ("shuffle", "shuffles"), |c| {
            match (player == Players::You, alone) {
                (true, true) => "your library".to_owned(),
                (true, false) | (false, true) => String::new(),
                (false, false) => format!("{} library", c.possessive(player)),
            }
        })
    }

    /// "Exchange your hand and graveyard."
    pub(super) fn exchange_zones(&mut self, exchange: crate::ExchangeZones) -> String {
        let crate::ExchangeZones {
            player,
            first,
            second,
        } = exchange;
        self.clause(player, ("exchange", "exchanges"), |c| {
            let whose = c.possessive(player);
            let (first, second) = (zone_name(first), zone_name(second));
            format!("{whose} {first} and {second}")
        })
    }

    /// Every object in `zone` that passes `filter`: "all creatures", "all artifacts and
    /// enchantments", "all creature cards in all graveyards". Oracle text says "each" of
    /// permanents whose mana value is compared with an amount the effect works out: "each
    /// artifact, creature, and enchantment with mana value less than or equal to the amount of
    /// {E} paid this way".
    pub(super) fn all_objects(&mut self, zone: Zone, filter: Filter) -> String {
        // "All creatures with power greater than target creature's power" compares with a target,
        // which needs no "where X is" that would follow one creature at a time.
        let counted = (filter.reads_amount())
            .is_some_and(|amount| !matches!(amount, Amount::Power(Objects::Target(_))));
        if zone == Zone::Battlefield && (counted || self.says_each()) {
            return format!("each {}", self.every_object(zone, filter, false));
        }
        format!("all {}", self.every_object(zone, filter, true))
    }

    /// The subject of a continuous or temporary modification: bare plural when `objects`
    /// is a battlefield set restricted beyond its card type, subtype, or chosen value
    /// ("creatures you control", "black creatures", "attacking creatures", "nonblack
    /// creatures"), and [`Ctx::objects`] otherwise ("all creatures", "all Sliver
    /// creatures").
    pub(super) fn modified_objects(&mut self, objects: Objects) -> String {
        if let Some(said) = self.this_and_group(objects) {
            return said;
        }
        if let Some(said) = self.all_for_now(objects) {
            return said;
        }
        if let Objects::All {
            zone: Zone::Battlefield,
            filter,
        } = objects
            && filter.reads_amount().is_none()
            && !self.says_each()
            && (super::filters::is_bare_subject(filter) || names_creature_type(filter))
        {
            return self.every_object(Zone::Battlefield, filter, true);
        }
        if let Some(said) = self.others_together(objects) {
            return said;
        }
        self.objects(objects)
    }

    /// "All other creatures get -1/-1 until end of turn" and "all non-Zombie creatures":
    /// what an effect that ends with the turn does to every permanent no player is named for.
    fn all_for_now(&mut self, objects: Objects) -> Option<String> {
        // A spell's fixed change to "non-Elf creatures" says no "all"; a trigger's does,
        // and so does a change by X.
        let varies = self.lasts_turn?;
        let (other, filter) = if let Objects::Other(&Objects::All {
            zone: Zone::Battlefield,
            filter,
        }) = objects
            // "Whenever this creature attacks, each other attacking creature gets".
            && (self.trigger).is_none_or(|t| t.event != crate::TriggerEvent::Attacks)
        {
            ("other ", filter)
        } else if let Objects::All {
            zone: Zone::Battlefield,
            filter,
        } = objects
            && says_not(filter)
            && (varies || self.trigger.is_some())
        {
            ("", filter)
        } else {
            return None;
        };
        if mentions_owner(filter) || filter.reads_amount().is_some() {
            return None;
        }
        // "Other Orc creatures get +1/+1": a creature type's creatures take no "all".
        if names_creature_type(filter) {
            return None;
        }
        let noun = self.every_object(Zone::Battlefield, filter, true);
        Some(format!("all {other}{noun}"))
    }

    pub(super) fn every_object(
        &mut self,
        zone: Zone,
        filter: Filter,
        plural_objects: bool,
    ) -> String {
        let kind = Kind::of_zone(zone);
        let noun = self.noun(filter, kind);
        let place = match (zone, mentions_owner(filter)) {
            (Zone::Battlefield | Zone::Stack, _) | (_, true) => String::new(),
            // "Creature cards in your graveyard" says where they are.
            (Zone::Graveyard, false) if names_owner_of_cards(filter) => String::new(),
            (zone, false) => format!(" in all {}", plural(zone_name(zone))),
        };
        let put_there = put_there(filter, plural_objects)
            .map_or_else(String::new, |put_there| format!(" {put_there}"));
        let noun_text = if plural_objects {
            noun.every(kind, true)
        } else {
            noun.each_one(kind)
        };
        format!("{noun_text}{place}{put_there}")
    }

    /// An instruction that ends the turn or restarts the game with carried cards in exile.
    pub(super) fn end_or_restart(&mut self, effect: &Effect) -> Vec<String> {
        let Effect::RestartGame { filter } = *effect else {
            return vec!["end the turn".to_owned()];
        };
        let kind = Kind::Card(Some(Zone::Exile));
        let cards = self.noun(filter, kind).plural(kind);
        vec![
            format!(
                "restart the game, leaving in exile all {cards} exiled with {}",
                self.this
            ),
            "then put those cards onto the battlefield under your control".to_owned(),
        ]
    }

    /// "Look at the top card of target player's library. You may put that card on the
    /// bottom of that player's library" (CR 701.29a).
    pub(super) fn fateseal(
        &mut self,
        player: Players,
        library: Players,
        count: Amount,
    ) -> Vec<String> {
        let looks = self.clause(player, ("look", "looks"), |c| {
            format!("at {}", c.top_cards(library, count))
        });
        self.may = true;
        let them = if matches!(count, Amount::Fixed(1)) {
            "that card"
        } else {
            "any number of them"
        };
        let puts = self.clause(player, ("put", "puts"), |c| {
            format!("{them} on the bottom of {} library", c.possessive(library))
        });
        vec![looks, puts]
    }

    /// Exile objects. A combat damage trigger's controller exiles from the damaged player's
    /// library. A group instruction such as "each player exiles" states the actors.
    pub(super) fn exile_clauses(&mut self, objects: Objects) -> Vec<String> {
        // "Exile cards equal to its mana value from the top of target player's library."
        let clause = if let Objects::LibraryTop {
            count: Amount::ManaValue(Objects::TriggeredOn),
            ..
        } = objects
        {
            let cards = self.objects(objects);
            self.plural = true;
            format!("exile {cards}")
        } else if let Objects::LibraryTop { players, .. } | Objects::LibraryBottom { players, .. } =
            objects
            && (self.group.is_some() || *players != Players::ThatPlayer)
        {
            let clause = self.clause(*players, ("exile", "exiles"), |c| c.objects(objects));
            // What was exiled is "those cards" next, or "that card" of one.
            self.plural = self.is_plural(objects);
            clause
        } else if self.in_graveyard && objects == Objects::This && !self.said_buried {
            self.acts(("exile", "exiles"), objects, " from your graveyard")
        } else if objects == Objects::TriggeredOnIn(Zone::Stack)
            && self.trigger.is_some_and(|trigger| trigger.event.is_cast())
        {
            "that player exiles it".to_owned()
        } else if objects
            == Objects::Matching(&Objects::TriggeredOn, Filter::InZone(Zone::Graveyard))
            && (self.trigger).is_some_and(|t| t.batched && t.event == TriggerEvent::Discards)
        {
            // "Whenever you discard one or more cards, exile them from your graveyard."
            "exile them from your graveyard".to_owned()
        } else if let Some(clause) = self.exile_from_two_zones(objects) {
            clause
        } else {
            self.acts(("exile", "exiles"), objects, "")
        };
        self.done_this_way = Some("exiled");
        // "Exile all opponents' graveyards": the zones themselves, with every card in them.
        let clause = if objects
            == (Objects::All {
                zone: Zone::Graveyard,
                filter: Filter::Whose(&Players::EachOpponent),
            }) {
            "exile all opponents' graveyards".to_owned()
        } else if objects
            == (Objects::InZoneOf {
                zone: Zone::Graveyard,
                players: &Players::EachPlayer,
                filter: Filter::Any,
            })
        {
            // The cards of every player's graveyard, where "all graveyards" names the zones.
            "exile all cards from all graveyards".to_owned()
        } else {
            clause
        };
        // Sunfall's "Incubate X, where X is the number of creatures exiled this way."
        if matches!(objects, Objects::All { .. }) {
            let counted = self.counted_objects(objects);
            self.exiled_this_way = Some(format!("the number of {counted} exiled this way"));
        }
        vec![clause]
    }

    /// Exile from the top of a library and describe what happens to the matching card.
    pub(super) fn exile_until_clauses(
        &mut self,
        player: Players,
        matching: ExileMatch,
        when_found: &Effect,
    ) -> Vec<String> {
        let mut named = None;
        let exile = self.clause(player, ("exile", "exiles"), |c| {
            let library = c.possessive(player);
            match matching {
                ExileMatch::Card { filter, below } => {
                    let kind = Kind::Card(None);
                    let matched = with_article(&c.noun(filter, kind).singular(kind));
                    let who = if player == Players::You { "you" } else { "they" };
                    let mut cards = format!("cards from the top of {library} library until {who} exile {matched}");
                    if let Some(below) = below {
                        cards.push_str(" whose mana value is less than ");
                        cards.push_str(&c.amount(below));
                    }
                    cards
                }
                ExileMatch::Cards { filter, count } => {
                    let kind = Kind::Card(None);
                    let matched = c.noun(filter, kind).plural(kind);
                    let who = if player == Players::You { "you" } else { "they" };
                    let number = if c.says_x(count) { "X".to_owned() } else { c.amount(count) };
                    named = Some(matched.clone());
                    format!("cards from the top of {library} library until {who} exile {number} {matched}")
                }
                ExileMatch::SharesTypeWithTriggeringSpell => {
                    format!("it, then exiles cards from the top of {library} library until they exile a card that shares a card type with it")
                }
                ExileMatch::TotalManaValue(least) => {
                    let who = if player == Players::You { "you have" } else { "that player has" };
                    format!("cards from the top of {library} library until {who} exiled cards with total mana value {least} or greater")
                }
            }
        });
        self.plural = named.is_some();
        let mut clauses = vec![exile];
        // The one card it stopped at is "that card", with no "for each".
        let mut found = if let Effect::ForEachObject {
            objects: Objects::Those,
            effect,
        } = *when_found
        {
            let saved = self.each.replace(EachObject {
                yours: player == Players::You,
                reference: FOUND_CARD,
            });
            let clauses = self.effect(effect);
            self.each = saved;
            clauses
        } else {
            self.effect(when_found)
        };
        if (matches!(matching, ExileMatch::SharesTypeWithTriggeringSpell)
            || matches!(when_found, Effect::MayCast { terms, .. } if terms.pay_life_mana_value))
            && let Some(clause) = found.first_mut()
        {
            *clause = clause.replacen("cast it", "cast that card", 1);
        }
        if let (Some(cards), Some(clause)) = (named, found.first_mut()) {
            // They come from the player's own library, so they are put there, not returned.
            *clause = clause
                .replacen(
                    "return them to the battlefield",
                    "put them onto the battlefield",
                    1,
                )
                .replacen(" under their owners' control", "", 1)
                .replacen("put them ", &format!("put those {cards} "), 1);
        }
        clauses.extend(found);
        clauses
    }

    /// "Target player reveals cards from the top of their library until they reveal a land
    /// card". What it revealed is "those cards" next.
    pub(super) fn reveal_until(&mut self, player: Players, filter: Filter, matches: u8) -> String {
        self.reveal_until_counted(player, filter, matches, None)
    }

    /// [`Ctx::reveal_until`], with "until they reveal X land cards, where X is ..." for an
    /// `amount`.
    pub(super) fn reveal_until_counted(
        &mut self,
        player: Players,
        filter: Filter,
        matches: u8,
        amount: Option<Amount>,
    ) -> String {
        self.discarded = None;
        self.those_named = None;
        let clause = self.clause(player, ("reveal", "reveals"), |c| {
            let library = c.possessive(player);
            let kind = Kind::Card(None);
            let noun = c.noun(filter, kind);
            // "Until you reveal X land cards", the spell's own X, is defined by the cost.
            let until = if let Some(Amount::X) = amount {
                format!("X {}", noun.plural(kind))
            } else if let Some(amount) = amount {
                format!("X {}, where X is {}", noun.plural(kind), c.amount(amount))
            } else if matches > 1 {
                format!("{} {}", number(matches), noun.plural(kind))
            } else {
                with_article(&noun.singular(kind))
            };
            // "Until you reveal", "until they reveal": the pronoun takes the plain verb.
            let who = if player == Players::You {
                "you"
            } else {
                "they"
            };
            format!("cards from the top of {library} library until {who} reveal {until}")
        });
        self.plural = true;
        clause
    }

    /// A sequence that begins by revealing cards and then acts on them, which Oracle text says
    /// in words of its own, followed by the clauses of the instructions after.
    pub(super) fn revealed_then(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let (mut clauses, used) = if let Some(clauses) = self.revealed_until_into_graveyard(effects)
        {
            (clauses, 2)
        } else if let Some(clauses) = self.revealed_top_into_hand(effects) {
            (clauses, 2)
        } else if let Some(clauses) = self.each_reveals_group(effects) {
            (clauses, 3)
        } else {
            self.hand_revealed_first(effects)?
        };
        clauses.extend(self.sequence(&effects[used..]));
        Some(clauses)
    }

    /// Balustrade Spy and Undercity Informer: "reveals cards from the top of their library
    /// until they reveal a land card, then puts those cards into their graveyard". The cards
    /// stay the revealing player's, so the graveyard is theirs.
    pub(super) fn revealed_until_into_graveyard(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let &[
            Effect::RevealUntil {
                player,
                filter,
                then: None,
            },
            Effect::PutIntoGraveyard(Objects::Those),
            ..,
        ] = effects
        else {
            return None;
        };
        let reveal = self.reveal_until(player, filter, 1);
        self.continued = true;
        let put = self.clause(player, ("put", "puts"), |c| {
            format!("those cards into {} graveyard", c.possessive(player))
        });
        Some(vec![format!("{reveal}, then {put}")])
    }

    /// A fixed number of cards goes on top, or any number goes on the bottom.
    pub(super) fn put_from_hand(&mut self, player: Players, count: Option<Amount>) -> Vec<String> {
        vec![self.clause(player, ("put", "puts"), |c| {
            let whose = c.possessive(player);
            if let Some(count) = count {
                let cards = c.count_of(count, "card", "cards");
                // One card has no order to choose.
                let order = if count == Amount::Fixed(1) {
                    ""
                } else {
                    " in any order"
                };
                format!("{cards} from {whose} hand on top of {whose} library{order}")
            } else {
                format!("any number of cards from {whose} hand on the bottom of {whose} library")
            }
        })]
    }

    /// "Put [objects] into their owners' libraries [position]" (CR 400.3).
    pub(super) fn put_into_library(
        &mut self,
        objects: Objects,
        position: LibraryPosition,
    ) -> Vec<String> {
        if let (
            Objects::InZoneOf {
                zone: Zone::Graveyard,
                players,
                filter: Filter::Any,
            },
            LibraryPosition::BottomRandom,
        ) = (objects, position)
        {
            self.discarded = None;
            self.those_named = None;
            let clause = self.clause(*players, ("put", "puts"), |c| {
                let whose = c.possessive(*players);
                format!(
                    "all the cards from {whose} graveyard on the bottom of {whose} library in a random order"
                )
            });
            self.plural = true;
            return vec![clause];
        }
        // "Put this card from your graveyard on top of your library".
        if objects == Objects::This && self.in_graveyard && position == LibraryPosition::Top {
            return vec![self.acts(
                ("put", "puts"),
                objects,
                " from your graveyard on top of your library",
            )];
        }
        // A single card can arrive in only one of the two zones of a dies-or-exiled trigger.
        let objects = if matches!(
            objects,
            Objects::And(
                Objects::TriggeredOnIn(Zone::Graveyard),
                Objects::TriggeredOnIn(Zone::Exile)
            )
        ) && self
            .trigger
            .is_some_and(|trigger| trigger.event == TriggerEvent::DiesOrExiled)
        {
            Objects::TriggeredOn
        } else {
            objects
        };
        let plural = self.per_lead(objects).is_empty() && self.is_plural(objects);
        // "Put target instant or sorcery card from your graveyard on top of your library": a
        // card in a graveyard is in its owner's (CR 404.1), so its owner is "you".
        // "For each of those cards [in your hand], ... put the card on top of your library."
        let each_yours =
            objects == Objects::Each && self.each.as_ref().is_some_and(|each| each.yours);
        let library = if objects == Objects::LookedAt
            && let Some(players) = self.looked_library
        {
            format!("{} library", self.possessive(players))
        } else if self.own_graveyard_target(objects)
            || self.put_into_your_graveyard(objects)
            || each_yours
        {
            "your library".to_owned()
        } else if self.opponents_graveyard_target(objects) {
            "their library".to_owned()
        } else {
            owners(plural, "library")
        };
        match position {
            // The rules let the owner order the cards even when the card does not say so.
            LibraryPosition::Top | LibraryPosition::TopOwnerOrder => {
                vec![self.acts(("put", "puts"), objects, &format!(" on top of {library}"))]
            }
            LibraryPosition::TopAnyOrder => vec![self.acts(
                ("put", "puts"),
                objects,
                &format!(" on top of {library} in any order"),
            )],
            // Another player orders them, so the cards are one player's.
            LibraryPosition::TopAnyOrderByController => vec![self.acts(
                ("put", "puts"),
                objects,
                " on top of that player's library in any order",
            )],
            // "Put all creatures on the bottom of their owners' libraries": the owners
            // arranging them is the rule (CR 401.4), which the card does not say.
            LibraryPosition::Bottom | LibraryPosition::BottomAnyOrder => vec![self.acts(
                ("put", "puts"),
                objects,
                &format!(" on the bottom of {library}"),
            )],
            LibraryPosition::BottomRandom => vec![self.acts(
                ("put", "puts"),
                objects,
                &format!(" on the bottom of {library} in a random order"),
            )],
            LibraryPosition::FromTop(n) => vec![self.acts(
                ("put", "puts"),
                objects,
                &format!(" into {library} {} from the top", ordinal(n)),
            )],
            LibraryPosition::Below(count) => vec![self.beneath_top(objects, &library, *count)],
            LibraryPosition::FromTopOrBottom(n) => {
                let place = format!("{} from the top or on the bottom", ordinal(n));
                vec![self.owner_puts(objects, plural, &place)]
            }
            LibraryPosition::TopOrBottom => self.owner_chooses_the_end(objects, plural),
        }
    }

    /// "Each player may put an artifact card from their hand onto the battlefield": each
    /// player's hidden pick of a card of their zone (CR 101.4a), and then the cards picked put
    /// onto the battlefield under their owners' control, said as one instruction. One
    /// player's pick, not inside [`Effect::ForEachPlayer`], says "that opponent may put ...".
    /// `None` for any other pair.
    pub(super) fn hidden_put(&mut self, effect: &Effect, next: &Effect) -> Option<String> {
        let (players, choose) = if let Effect::ForEachPlayer {
            players,
            starting_with_you: false,
            effect,
        } = *effect
        {
            (Some(players), effect)
        } else {
            (None, effect)
        };
        let (
            &Effect::Choose {
                player,
                among:
                    Objects::InZoneOf {
                        zone,
                        players: whose,
                        filter,
                    },
                hidden: true,
                prompt,
                ..
            },
            &Effect::PutOntoBattlefield(&PutOnto {
                objects: Objects::Those,
                under: None,
                tapped,
                linked: false,
                attacking,
                counters: &[],
                changed: &[],
                attacking_if,
                counters_if: None,
            }),
        ) = (choose, next)
        else {
            return None;
        };
        let saved = match players {
            Some(players) => self.group.replace(players),
            None => self.group,
        };
        // A pick of several says "up to" where a pick of one says "may": "Put up to two
        // creature cards from your hand onto the battlefield" (Tooth and Nail).
        let several = prompt.most > 1;
        self.may = !several || (prompt.most == u16::MAX && players.is_some());
        // "If that card is an enchantment card, it enters tapped and attacking."
        // The controller chooses what it attacks, which goes unsaid (Arni Metalbrow).
        let attacks_any = attacking == Some(Attacking::Players(Defenders::EachOpponent))
            && attacking_if.is_none()
            && tapped;
        let conditional = match (attacking, attacking_if) {
            (None | Some(Attacking::ThatPlayer), None) => None,
            _ if attacks_any => None,
            (Some(_), Some(&filter)) if tapped => Some(filter),
            _ => return None,
        };
        let tapped = if attacking == Some(Attacking::ThatPlayer) && attacking_if.is_none() {
            // "Onto the battlefield tapped and attacking that opponent" (Kaalia of the Vast).
            if !tapped {
                return None;
            }
            " tapped and attacking that opponent"
        } else if attacks_any {
            " tapped and attacking"
        } else if tapped && conditional.is_none() {
            " tapped"
        } else {
            ""
        };
        let clause = self.clause(player, ("put", "puts"), |c| {
            let owner = c.possessive(*whose);
            let mut noun = c.noun(filter, Kind::Card(None));
            noun.say_zone(format!("from {owner} {}", zone_name(zone)));
            let noun = match u8::try_from(prompt.most) {
                Ok(most) if several => {
                    format!("up to {} {}", number(most), noun.plural(Kind::Card(None)))
                }
                _ if prompt.most == u16::MAX => {
                    format!("any number of {}", noun.plural(Kind::Card(None)))
                }
                _ => noun.indefinite(Kind::Card(None)),
            };
            format!("{noun} onto the battlefield{tapped}")
        });
        self.group = saved;
        // One player's pick is named again by its kind, as Oracle text says "that creature".
        self.put_from_your_hand = *whose == Players::You && players.is_none();
        if players.is_none() && !several {
            self.put_from_hand = Some(self.noun(filter, Kind::Card(None)).that_permanent());
        }
        let mut text = Self::opponent_wording(player, clause);
        if let Some(filter) = conditional {
            let noun = self
                .noun(filter, Kind::Card(None))
                .indefinite(Kind::Card(None));
            text.push_str(". If that card is ");
            text.push_str(&noun);
            text.push_str(", it enters tapped and attacking");
        }
        Some(text)
    }
}

/// Whether `filter` says whose the cards are ([`Filter::Owned`]), which in a graveyard names the
/// graveyard.
fn names_owner_of_cards(filter: Filter) -> bool {
    if let Filter::All(parts) = filter {
        parts.iter().any(|&part| names_owner_of_cards(part))
    } else {
        matches!(filter, Filter::Owned(_))
    }
}

/// "Its owner's hand", or "their owners' hands" for several (CR 400.3).
pub(super) fn owners(plural: bool, zone: &str) -> String {
    if plural {
        let zones = if zone == "control" {
            "control".to_owned()
        } else {
            super::words::plural(zone)
        };
        format!("their owners' {zones}")
    } else {
        format!("its owner's {zone}")
    }
}

impl Ctx {
    /// Whether `objects` is one target that must be a card in an opponent's graveyard.
    pub(super) fn opponents_graveyard_target(&self, objects: Objects) -> bool {
        let Objects::Target(n) = objects else {
            return false;
        };
        let opponents = |filter: &crate::Filter| {
            matches!(
                *filter,
                crate::Filter::Whose(&Players::EachOpponent)
                    | crate::Filter::Owned(&Players::EachOpponent)
            )
        };
        self.targets.get(n.index()).is_some_and(|spec| {
            spec.kind == crate::TargetKind::GraveyardCard
                && !spec.several()
                && match spec.filter {
                    crate::Filter::All(filters) => filters.iter().any(opponents),
                    filter => opponents(&filter),
                }
        })
    }

    /// Whether `objects` is a target that must be a card in its chooser's own graveyard.
    pub(super) fn own_graveyard_target(&self, objects: Objects) -> bool {
        if let Objects::And(first, then) = objects {
            return self.own_graveyard_target(*first) && self.own_graveyard_target(*then);
        }
        let Objects::Target(spec) = objects else {
            // "That card", which the trigger says was put into your graveyard.
            return objects == Objects::TriggeredOn && self.put_into_your_graveyard_by_opponent();
        };
        self.targets.get(spec.index()).is_some_and(|t| {
            matches!(
                t.kind,
                crate::TargetKind::GraveyardCard | crate::TargetKind::GraveyardOrExiledCard
            ) && only_yours(t.filter)
        })
    }

    /// Whether `objects` is several target cards in an opponent's graveyard, which Oracle text
    /// returns "to their hand".
    pub(super) fn opponents_graveyard_targets(&self, objects: Objects) -> bool {
        let Objects::Target(spec) = objects else {
            return false;
        };
        self.is_plural(objects)
            && self.targets.get(spec.index()).is_some_and(|target| {
                target.kind == crate::TargetKind::GraveyardCard
                    && target.filter == Filter::Owned(&Players::EachOpponent)
            })
    }

    /// Whether `objects` is what was chosen for "any number of target" permanents.
    pub(super) fn any_number_of_targets(&self, objects: Objects) -> bool {
        let Objects::Target(spec) = objects else {
            return false;
        };
        (self.targets.get(spec.index()))
            .is_some_and(|spec| spec.count == u8::MAX && !spec.up_to_x && !spec.up_to_carried)
    }

    /// Whether `objects` is permanents you control, which Oracle text returns to "their
    /// owner's hand": "all creatures you control", "two target lands you control".
    pub(super) fn all_you_control(&self, objects: Objects) -> bool {
        let yours = |filter: Filter| {
            filter == Filter::Whose(&Players::You)
                || matches!(filter, Filter::All(parts) if parts.contains(&Filter::Whose(&Players::You)))
        };
        if let Objects::And(first, then) = objects {
            self.all_you_control(*first) && self.all_you_control(*then)
        } else if let Objects::Target(spec) = objects {
            (self.targets.get(spec.index()))
                .is_some_and(|t| t.kind == crate::TargetKind::Permanent && yours(t.filter))
        } else if let Objects::All {
            zone: Zone::Battlefield,
            filter,
        } = objects
        {
            yours(filter)
        } else {
            objects == Objects::This
        }
    }

    /// Whether `objects` is the card a "put into your graveyard" trigger saw: a card in a
    /// graveyard is in its owner's (CR 404.1), so its library and hand are "yours".
    pub(super) fn put_into_your_graveyard(&self, objects: Objects) -> bool {
        objects == Objects::TriggeredOn
            && self.trigger.is_some_and(|trigger| {
                graveyard_arrival(trigger.event) && trigger.whose == Players::You
            })
    }
}

/// Whether the trigger names a card being put into a graveyard.
fn graveyard_arrival(event: TriggerEvent) -> bool {
    matches!(
        event,
        TriggerEvent::PutIntoGraveyard { .. } | TriggerEvent::PutIntoGraveyardFrom(_)
    )
}

/// Whether every card `filter` accepts is yours: it says so, or each of its alternatives does.
fn only_yours(filter: Filter) -> bool {
    if let Filter::All(parts) = filter {
        parts.iter().any(|&part| only_yours(part))
    } else if let Filter::AnyOf(each) = filter {
        each.iter().all(|&one| only_yours(one))
    } else {
        matches!(
            filter,
            Filter::Whose(Players::You) | Filter::Owned(Players::You)
        )
    }
}

/// "Your graveyard, hand, and/or library for [cards] and put it onto the battlefield. If you
/// search your library this way, shuffle": a search whose player chooses the zones. `found`
/// reads "..., reveal it, and put it into your hand", or "... and put it onto the
/// battlefield" where one verb follows.
pub(super) fn either_search(
    (whose, zones, cards): (&str, &[String], &str),
    found: &str,
    own_search: bool,
) -> String {
    let found = if found.contains(", put") {
        format!(", {}", found.replacen(", put", ", and put", 1))
    } else {
        format!(" and {found}")
    };
    let zones = super::words::list(zones, "and/or");
    // Another player who searches is "they": "if they search their library this way, they
    // shuffle".
    let (who, shuffles) = if own_search {
        ("you", "shuffle")
    } else {
        ("they", "they shuffle")
    };
    format!(
        "{whose} {zones} for {cards}{found}. If {who} search {whose} library this way, {shuffles}"
    )
}

/// Whether `filter` leaves out a type or a subtype: "nonartifact", "non-Zombie".
fn says_not(filter: Filter) -> bool {
    if let Filter::All(parts) = filter {
        parts.iter().any(|&part| says_not(part))
    } else if let Filter::Not(inner) = filter {
        matches!(
            *inner,
            Filter::Types(_) | Filter::SubtypeWord(_) | Filter::Supertypes(_)
        )
    } else {
        false
    }
}

/// Whether `filter` is the creatures of one creature type, which Oracle text calls "Goblin
/// creatures" without "all". Slivers are the type whose cards say "All Sliver creatures".
fn names_creature_type(filter: Filter) -> bool {
    matches!(
        filter,
        Filter::All(&[Filter::SubtypeWord(word), Filter::Types(Types::CREATURE)]
            | &[Filter::Types(Types::CREATURE), Filter::SubtypeWord(word)])
            if word.read(&crate::Words::NONE).name() != "Sliver"
    )
}
