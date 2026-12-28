//! The wording of triggers that need a helper of their own: damage dealt to a player, blocking
//! and blocked-by, graveyard triggers, batched subjects and whose step.

use super::super::filters::{Kind, zone_name};
use super::super::words::{self, ordinal, step_name};
use super::Ctx;
use crate::continuous::Duration;
use crate::effect::{Amount, Comparison, Condition, Objects, Players, Span, Tally};
use crate::ids::{TurnStep, Zone, ZoneSet};
use crate::trigger::{DamageTaker, Dealing, Subject, Trigger, TriggerEvent};

mod transforms;

pub(super) use transforms::named_before_the_verb;

impl Ctx {
    /// "Whenever you play a land" ([`TriggerEvent::PlaysLand`]).
    pub(super) fn plays_land_text(&mut self, trigger: &Trigger, play: &str) -> String {
        // "When you play another land" is City of Traitors' wording, whose ability
        // sacrifices it; the others say "whenever".
        let (word, land) = match trigger.subject {
            Subject::Another(crate::Filter::Any) => ("when", "another land".to_owned()),
            Subject::Another(filter) => {
                let noun = self.noun(filter, Kind::Permanent).singular(Kind::Permanent);
                ("when", format!("another {noun}"))
            }
            Subject::A(crate::Filter::Any)
            | Subject::This
            | Subject::AttachedTo
            | Subject::Carried(_)
            | Subject::AttackingYouOrYourPlaneswalkers
            | Subject::ThisOr(_) => ("whenever", "a land".to_owned()),
            Subject::A(filter) => (
                "whenever",
                self.noun(filter, Kind::Permanent)
                    .indefinite(Kind::Permanent),
            ),
        };
        format!("{word} {play} {land}")
    }

    /// "Whenever you gain or lose life": the two life events of one player, in either order.
    pub(in crate::render) fn gains_or_loses_life(&mut self, trigger: &Trigger) -> Option<String> {
        let mut events = trigger.events();
        let (first, second) = (events.next()?, events.next()?);
        let both = matches!(
            (first.event, second.event),
            (TriggerEvent::GainsLife, TriggerEvent::LosesLife)
                | (TriggerEvent::LosesLife, TriggerEvent::GainsLife)
        );
        if !both || first.whose != second.whose || events.next().is_some() {
            return None;
        }
        let (who, third) = self.trigger_player(first.whose);
        let verbs = if third {
            "gains or loses"
        } else {
            "gain or lose"
        };
        Some(format!("whenever {who} {verbs} life"))
    }

    /// "Whenever one or more opponents each lose exactly 1 life"
    /// ([`TriggerEvent::LosesExactLife`]).
    pub(super) fn loses_exact_life_text(&mut self, trigger: &Trigger, n: u8) -> String {
        let who = match trigger.whose {
            Players::EachOpponent => "one or more opponents each".to_owned(),
            Players::EachPlayer => "one or more players each".to_owned(),
            other => self.trigger_player(other).0,
        };
        format!("whenever {who} lose exactly {n} life")
    }

    /// `who` "casts or copies a spell". A number is of the casts alone: "casts a spell other than
    /// the first spell they cast each turn or copies a spell".
    pub(in crate::render) fn cast_or_copy_text(
        &mut self,
        trigger: &Trigger,
        who: &str,
        third: bool,
    ) -> String {
        let (cast, copy) = [("cast", "copy"), ("casts", "copies")][usize::from(third)];
        if trigger.cast_number.is_none() {
            return self.cast_trigger_text(trigger, &format!("{who} {cast} or {copy}"), None);
        }
        let casts = self.cast_trigger_text(trigger, &format!("{who} {cast}"), None);
        let spell = if let Subject::A(filter) = trigger.subject {
            self.noun(filter, Kind::Spell).indefinite(Kind::Spell)
        } else {
            "a spell".to_owned()
        };
        format!("{casts} or {copy} {spell}")
    }

    /// A player casts a spell, optionally specifying its previous zone.
    pub(in crate::render) fn cast_trigger_text(
        &mut self,
        trigger: &Trigger,
        cast: &str,
        from: Option<Zone>,
    ) -> String {
        use crate::trigger::CastNumber;

        if let Some(number) = trigger.cast_number {
            return match number {
                CastNumber::InTurn(n) => {
                    format!("whenever the {} spell of a turn is cast", ordinal(n))
                }
                CastNumber::ByCaster(n) => {
                    let whose = if trigger.whose == Players::You {
                        "your"
                    } else {
                        "their"
                    };
                    format!("whenever {cast} {whose} {} spell each turn", ordinal(n))
                }
                CastNumber::InTurnMatching(n) => format!(
                    "whenever the {} {} of a turn is cast",
                    ordinal(n),
                    self.counted_spell(trigger)
                ),
                CastNumber::ByCasterMatching(n) => {
                    let whose = if trigger.whose == Players::You {
                        "your"
                    } else {
                        "their"
                    };
                    let spell = self.counted_spell(trigger);
                    format!("whenever {cast} {whose} {} {spell} each turn", ordinal(n))
                }
                CastNumber::ByCasterAtLeast(n) => {
                    let they = ["they", "you"][usize::from(trigger.whose == Players::You)];
                    let earlier = match n {
                        0..=2 => "first spell".to_owned(),
                        _ => format!("first {} spells", crate::render::words::number(n - 1)),
                    };
                    format!(
                        "whenever {cast} a spell other than the {earlier} {they} cast each turn"
                    )
                }
            };
        }

        let spell = match trigger.subject {
            // Ancient Cornucopia's "Whenever you cast a spell that's one or more colors".
            Subject::A(crate::Filter::Colored) => {
                format!(
                    "a spell that's {}",
                    super::super::protection::ONE_OR_MORE_COLORS
                )
            }
            Subject::A(crate::Filter::Chosen(crate::ChosenKind::CardName)) => {
                "a spell with the chosen name".to_owned()
            }
            Subject::A(filter) => self.noun(filter, Kind::Spell).indefinite(Kind::Spell),
            Subject::Another(filter) => {
                format!(
                    "another {}",
                    self.noun(filter, Kind::Spell).singular(Kind::Spell)
                )
            }
            // Only the player who casts a spell controls its cast trigger, so Oracle text says
            // "When you cast this spell".
            Subject::This if from.is_none() => return "when you cast this spell".to_owned(),
            Subject::This => self.this.clone(),
            Subject::AttachedTo => self.attached_to(),
            Subject::AttackingYouOrYourPlaneswalkers | Subject::Carried(_) | Subject::ThisOr(_) => {
                unreachable!("the card table refuses this subject for a cast trigger")
            }
        };
        let spell = if trigger.chosen_type {
            format!("{spell} of that type")
        } else {
            spell
        };
        if trigger.this_turn {
            let cast = cast.replacen(" cast", " next cast", 1);
            return format!("when {cast} {spell} this turn");
        }
        if let Some(zone) = from {
            let name = zone_name(zone);
            // "From your graveyard" for your own spells, but "from exile".
            // A card in your graveyard is one you own, so "a spell from your graveyard" says
            // both (CR 404.1).
            let spell = if zone == Zone::Graveyard && trigger.whose == Players::You {
                spell.replacen(" you own", "", 1)
            } else {
                spell
            };
            if zone == Zone::Hand || zone == Zone::Graveyard && trigger.whose == Players::You {
                let whose = if trigger.whose == Players::You {
                    "your"
                } else {
                    "their"
                };
                format!("whenever {cast} {spell} from {whose} {name}")
            } else {
                format!("whenever {cast} {spell} from {name}")
            }
        } else {
            format!("whenever {cast} {spell}")
        }
    }

    /// A player dealt damage: "whenever you're dealt damage", "whenever an opponent is dealt
    /// combat damage", and with the source named, "whenever a creature deals damage to you",
    /// "whenever a source deals damage to you". The permanent form is
    /// [`Ctx::object_trigger_text`]'s.
    pub(super) fn dealt_damage_text(
        &mut self,
        trigger: &Trigger,
        to: DamageTaker,
        dealing: Dealing,
    ) -> String {
        let damage = super::damage::damage_phrase(dealing);
        // "Whenever one or more Heroes you control deal damage to a player".
        if trigger.is_batched_by_source()
            && let Some(sources) = self.batched_subject(trigger, Kind::Permanent)
        {
            let (whom, _) = self.trigger_player(trigger.whose);
            return format!("whenever {sources} deal {damage} to {whom}");
        }
        if trigger.batched {
            let whom = match trigger.whose {
                Players::EachOpponent => "opponents",
                _ => "players",
            };
            return format!("whenever one or more {whom} are dealt {damage}");
        }
        let (whom, third) = self.trigger_player(trigger.whose);
        if to == DamageTaker::PlayerOrPlaneswalker {
            let control = if third { "controls" } else { "control" };
            return format!(
                "whenever {damage} is dealt to {whom} or a planeswalker {whom} {control}"
            );
        }
        if to == DamageTaker::PermanentBySource {
            let subject = self.damaged_permanent(trigger.subject);
            // Only a creature deals combat damage (CR 510.1).
            let source = match dealing {
                Dealing::Combat => "a creature",
                Dealing::Any | Dealing::Noncombat => "a source",
            };
            return format!("whenever {source} deals {damage} to {subject}");
        }
        if !matches!(
            to,
            DamageTaker::PlayerBySource | DamageTaker::PlayerOrPermanentBySource
        ) {
            let verb = match (trigger.whose, third) {
                (Players::You, _) => "you're".to_owned(),
                (_, true) => format!("{whom} is"),
                (_, false) => format!("{whom} are"),
            };
            return format!("whenever {verb} dealt {damage}");
        }
        let or_permanent = to == DamageTaker::PlayerOrPermanentBySource;
        let source = match trigger.subject {
            Subject::A(crate::Filter::Any) => "a source".to_owned(),
            // A spell deals damage too (CR 120.1), so the source is no permanent.
            Subject::A(crate::Filter::Whose(&Players::EachOpponent)) if or_permanent => {
                "a source an opponent controls".to_owned()
            }
            Subject::A(crate::Filter::Whose(&Players::You)) if or_permanent => {
                "a source you control".to_owned()
            }
            Subject::A(filter @ (crate::Filter::Chosen(_) | crate::Filter::ColorWords(_))) => {
                self.noun(filter, Kind::Source).indefinite(Kind::Source)
            }
            Subject::A(filter) => self
                .noun(filter, Kind::Permanent)
                .indefinite(Kind::Permanent),
            Subject::Another(filter) => format!(
                "another {}",
                self.noun(filter, Kind::Permanent).singular(Kind::Permanent)
            ),
            Subject::AttachedTo => self.attached_to(),
            Subject::This
            | Subject::ThisOr(_)
            | Subject::Carried(_)
            | Subject::AttackingYouOrYourPlaneswalkers => self.this.clone(),
        };
        let permanent = match trigger.whose {
            _ if !or_permanent => String::new(),
            Players::You => " or a permanent you control".to_owned(),
            Players::EachOpponent => " or a permanent an opponent controls".to_owned(),
            _ => " or a permanent they control".to_owned(),
        };
        format!("whenever {source} deals {damage} to {whom}{permanent}")
    }

    /// The permanent a source deals damage to: "this creature", "a creature you control".
    fn damaged_permanent(&mut self, subject: Subject) -> String {
        match subject {
            Subject::A(filter) => self
                .noun(filter, Kind::Permanent)
                .indefinite(Kind::Permanent),
            Subject::Another(filter) => format!(
                "another {}",
                self.noun(filter, Kind::Permanent).singular(Kind::Permanent)
            ),
            Subject::AttachedTo => self.attached_to(),
            Subject::This
            | Subject::ThisOr(_)
            | Subject::Carried(_)
            | Subject::AttackingYouOrYourPlaneswalkers => self.this.clone(),
        }
    }

    /// "Becomes the target of a spell or ability an opponent controls", or "of a backup
    /// ability" ([CR 702.165](https://yawgatog.com/resources/magic-rules/#R702165)).
    pub(super) fn becomes_target(&mut self, trigger: &Trigger) -> String {
        let what = match trigger.event {
            TriggerEvent::BecomesTargetOfBackupAbility => "a backup ability".to_owned(),
            TriggerEvent::PlayerOrPermanentBecomesTargetOfAbility => "an ability".to_owned(),
            TriggerEvent::BecomesTargetOfAbilityOf(filter) => {
                let source = self
                    .noun(*filter, Kind::Permanent)
                    .indefinite(Kind::Permanent);
                format!("an ability of {source}")
            }
            TriggerEvent::BecomesTargetOfSpellOf(filter)
            | TriggerEvent::BecomesTargetOfSpellPermanentOf(filter) => {
                self.noun(*filter, Kind::Spell).indefinite(Kind::Spell)
            }
            event if event.targets_with_either() => "a spell or ability".to_owned(),
            _ => "a spell".to_owned(),
        };
        let mut verb = format!("becomes the target of {what}");
        if trigger.whose == Players::EachOpponent {
            verb.push_str(" an opponent controls");
        } else if trigger.whose == Players::You {
            verb.push_str(" you control");
        }
        verb
    }

    /// "Whenever a permanent you control transforms or a permanent you control enters
    /// transformed": one ability with those two events.
    pub(in crate::render) fn transforms_or_enters_transformed(
        &mut self,
        trigger: &Trigger,
    ) -> Option<String> {
        let mut events = trigger.events();
        let (first, second) = (events.next()?, events.next()?);
        if first.event != TriggerEvent::Transforms
            || second.event != TriggerEvent::EntersTransformed
            || events.next().is_some()
        {
            return None;
        }
        let transforms = self.trigger_text(first);
        let enters = self.trigger_text(second);
        let enters = enters.strip_prefix("whenever ").unwrap_or(&enters);
        Some(format!("{transforms} or {enters}"))
    }

    /// "Whenever this creature enters or becomes the target of an Aura spell" and "whenever this
    /// Aura enters or enchanted creature becomes the target of an Aura spell": one ability with
    /// those two events.
    pub(in crate::render) fn enters_or_becomes_target(
        &mut self,
        trigger: &Trigger,
    ) -> Option<String> {
        let mut events = trigger.events();
        let (first, second) = (events.next()?, events.next()?);
        if first.event != TriggerEvent::Enters
            || !matches!(first.subject, Subject::This)
            || !matches!(second.event, TriggerEvent::BecomesTargetOfSpellOf(_))
            || events.next().is_some()
        {
            return None;
        }
        let targeted = self.trigger_text(second);
        let mut targeted = targeted.strip_prefix("whenever ").unwrap_or(&targeted);
        if matches!(second.subject, Subject::This) {
            targeted = (targeted.strip_prefix(&self.this)).map_or(targeted, str::trim_start);
        }
        Some(format!("whenever {} enters or {targeted}", self.this))
    }

    /// "becomes blocked", or "becomes blocked by a non-Wall creature" with the filter the
    /// opposing creature must pass.
    pub(super) fn blocked_by(&mut self, verb: &str, by: Option<&crate::Filter>) -> String {
        match by {
            None => verb.to_owned(),
            Some(filter) => {
                let creature = self
                    .noun(*filter, Kind::Permanent)
                    .indefinite(Kind::Permanent);
                format!("{verb} by {creature}")
            }
        }
    }

    /// "At the beginning of your upkeep", "at the beginning of combat on your turn", "at the end
    /// of combat on your turn": a trigger on a step.
    pub(super) fn step_text(&mut self, trigger: &Trigger, step: TurnStep) -> String {
        // "At the beginning of each combat this turn", of a delayed ability that lasts the turn.
        if trigger.until == Some(Duration::EndOfTurn) && trigger.whose == Players::EachPlayer {
            return format!("at the beginning of each {} this turn", step_name(step));
        }
        // Every such step while it lasts, not the next one alone.
        if trigger.until == Some(Duration::WhileAnyCarriedExiled) {
            return format!(
                "for as long as any of those cards remain exiled, at the beginning of each \
                 player's {}",
                step_name(step)
            );
        }
        let yours = trigger.whose == Players::You
            && !trigger.delayed
            && !trigger.next_turn
            && !trigger.exact_turn;
        if step == TurnStep::BeginningOfCombat
            && let Some(combat) = words::combat_trigger(trigger)
        {
            return combat.to_owned();
        }
        if yours && step == TurnStep::PostcombatMain {
            return "at the beginning of each of your postcombat main phases".to_owned();
        }
        if step == TurnStep::EndOfCombat {
            if yours {
                return "at the end of combat on your turn".to_owned();
            }
            if trigger.this_turn {
                return "at this turn's next end of combat".to_owned();
            }
            // "Destroy that creature at end of combat": the next end of combat step, which Oracle
            // text words without "the beginning of" or "step".
            // An ability that triggers at every end of combat is worded the same (Greater
            // Werewolf, Kjeldoran Frostbeast).
            if trigger.whose == Players::EachPlayer {
                return "at end of combat".to_owned();
            }
        }
        format!(
            "at the beginning of {}",
            self.whose_step(trigger, step_name(step))
        )
    }

    /// "blocks a creature with flying": the filter an attacker it blocks must pass.
    pub(super) fn blocks_what(&mut self, what: &crate::Filter) -> String {
        let creature = self
            .noun(*what, Kind::Permanent)
            .indefinite(Kind::Permanent);
        format!("blocks {creature}")
    }

    /// "Exploits a nontoken creature" ([`TriggerEvent::ExploitsMatching`]).
    pub(super) fn exploits_what(&mut self, what: &crate::Filter) -> String {
        let creature = self
            .noun(*what, Kind::Permanent)
            .indefinite(Kind::Permanent);
        format!("exploits {creature}")
    }

    /// "Whenever one or more cards are put into exile from graveyards and/or the battlefield"
    /// or "from your library and/or your graveyard" ([`TriggerEvent::PutIntoExile`]).
    pub(super) fn exile_trigger_text(&mut self, trigger: &Trigger, from: ZoneSet) -> String {
        if matches!(trigger.subject, Subject::This) {
            let this = &self.this;
            return format!("when {this} is put into exile from the battlefield");
        }
        let cards = self
            .batched_subject(trigger, Kind::Card(None))
            .unwrap_or_else(|| "a card".to_owned());
        if from.is_all_but_exile() {
            return format!("whenever {cards} are put into exile");
        }
        let anyones = trigger.whose == Players::EachPlayer;
        let whose = self.zone_owner(trigger.whose);
        let zones: Vec<String> = [
            (Zone::Library, "library", "libraries"),
            (Zone::Graveyard, "graveyard", "graveyards"),
            (Zone::Battlefield, "the battlefield", "the battlefield"),
        ]
        .into_iter()
        .filter(|&(zone, ..)| from.contains(zone))
        .map(|(_, one, all)| {
            if anyones {
                all.to_owned()
            } else {
                format!("{whose} {one}")
            }
        })
        .collect();
        format!(
            "whenever {cards} are put into exile from {}",
            zones.join(" and/or ")
        )
    }

    /// "Whenever one or more creatures you control and/or creature cards in your graveyard are put
    /// into exile" ([`TriggerEvent::PermanentOrCardPutIntoExile`]).
    pub(super) fn exile_of_either_text(&mut self, trigger: &Trigger, from: ZoneSet) -> String {
        if matches!(trigger.subject, Subject::This) {
            return self.exile_trigger_text(trigger, from);
        }
        if !trigger.batched {
            return self.each_exiled_text(trigger);
        }
        let mut said = Vec::new();
        if from.contains(Zone::Battlefield) {
            said.extend(self.batched_subject(trigger, Kind::Permanent));
        }
        if from.contains(Zone::Graveyard)
            && let Subject::A(filter) = trigger.subject
        {
            let kind = Kind::of_zone(Zone::Graveyard);
            said.push(self.noun(filter, kind).plural(kind));
        }
        format!("whenever {} are put into exile", said.join(" and/or "))
    }

    /// A card arriving in or leaving a graveyard: "when this card is put into your graveyard
    /// from your library", "whenever an instant or sorcery card leaves your graveyard".
    pub(super) fn graveyard_trigger_text(&mut self, trigger: &Trigger) -> String {
        // "Whenever a land you control is put into a graveyard from the battlefield": what was a
        // permanent is named as one.
        let kind = if trigger.event.to_graveyard_from_battlefield() {
            Kind::Permanent
        } else {
            Kind::Card(None)
        };
        let (word, card) = match self.batched_subject(trigger, kind) {
            Some(card) => ("whenever", card),
            None => match trigger.subject {
                Subject::A(filter) => ("whenever", self.noun(filter, kind).indefinite(kind)),
                Subject::Another(filter) => (
                    "whenever",
                    format!("another {}", self.noun(filter, kind).singular(kind)),
                ),
                Subject::Carried(filter) => ("when", self.marked_carried_subject(filter)),
                Subject::This
                | Subject::AttachedTo
                | Subject::AttackingYouOrYourPlaneswalkers
                | Subject::ThisOr(_) => ("when", self.this.clone()),
            },
        };
        let graveyard = format!("{} graveyard", self.zone_owner(trigger.whose));
        let origin = |zone| match zone {
            Zone::Battlefield
            | Zone::Stack
            | Zone::Merged
            | Zone::Outside
            | Zone::Ante
            | Zone::Command => format!("the {}", zone_name(zone)),
            Zone::Exile | Zone::Nowhere => zone_name(zone).to_owned(),
            Zone::Library | Zone::Hand | Zone::Graveyard => {
                let whose = match trigger.whose {
                    Players::You => "your",
                    Players::EachPlayer => "a",
                    Players::EachOpponent
                    | Players::Target(_)
                    | Players::ControllerOf(_)
                    | Players::OwnerOf(_)
                    | Players::Enchanted
                    | Players::DefendingPlayer
                    | Players::GiftRecipient
                    | Players::Chosen
                    | Players::MostLife
                    | Players::LeastLife
                    | Players::Who(..)
                    | Players::ThatPlayer
                    | Players::SubgameNonwinners
                    | Players::ClashOpponent
                    | Players::Unable
                    | Players::OpponentsUnable
                    | Players::SacrificedThisWay
                    | Players::LostLifeThisTurn
                    | Players::TargetOrController(_)
                    | Players::DamagedThisWay
                    | Players::Unpaid
                    | Players::WithNumber(_)
                    | Players::DidntDiscard(_)
                    | Players::DidntDiscardCount { .. }
                    | Players::DealtCombatDamageByThisThisTurn
                    | Players::AttackedByThisTurn(_)
                    | Players::OpponentsWhoAttackedYou
                    | Players::OpponentsWho(_)
                    | Players::OpponentsControllingMore(_)
                    | Players::EachOther(_) => "their",
                };
                format!("{whose} {}", zone_name(zone))
            }
        };
        let from = match trigger.event {
            TriggerEvent::PutIntoGraveyard { from: Some(zone) } => origin(zone),
            TriggerEvent::PutIntoGraveyard { from: None }
            | TriggerEvent::PutIntoGraveyardFrom(ZoneSet::ALL) => "anywhere".to_owned(),
            TriggerEvent::PutIntoGraveyardFrom(zones)
                if zones == ZoneSet::ALL.without(ZoneSet::BATTLEFIELD) =>
            {
                "anywhere other than the battlefield".to_owned()
            }
            TriggerEvent::PutIntoGraveyardFrom(zones) => {
                super::super::words::list(&zones.iter().map(origin).collect::<Vec<_>>(), "or")
            }
            TriggerEvent::ReturnedFromGraveyardToHand => {
                let hand = format!("{} hand", self.zone_owner(trigger.whose));
                return format!("{word} {card} is put into {hand} from {graveyard}");
            }
            _ => {
                let verb = if trigger.batched { "leave" } else { "leaves" };
                return format!("{word} {card} {verb} {graveyard}");
            }
        };
        let verb = if trigger.batched { "are" } else { "is" };
        // "When target creature is put into your graveyard this turn": the creature a delayed
        // ability watches is on the battlefield, so the text need not say where it comes from.
        if matches!(trigger.subject, Subject::Carried(_)) {
            return format!("{word} {card} {verb} put into {graveyard}");
        }
        format!("{word} {card} {verb} put into {graveyard} from {from}")
    }

    /// The plural subject of a trigger that counts a simultaneous zone change once.
    pub(super) fn batched_subject(&mut self, trigger: &Trigger, kind: Kind) -> Option<String> {
        if !trigger.batched {
            return None;
        }
        let (this, other, filter) = match trigger.subject {
            Subject::A(filter) => (String::new(), "", filter),
            Subject::Another(filter) => (String::new(), "other ", filter),
            // "This creature and/or one or more other nontoken creatures you control".
            Subject::ThisOr(filter) => (format!("{} and/or ", self.this), "other ", filter),
            Subject::This
            | Subject::AttachedTo
            | Subject::Carried(_)
            | Subject::AttackingYouOrYourPlaneswalkers => {
                return None;
            }
        };
        let whose = match (trigger.event, trigger.whose) {
            (
                TriggerEvent::Dies
                | TriggerEvent::DiesTotalingPower
                | TriggerEvent::Leaves
                | TriggerEvent::LeavesWithoutDying
                | TriggerEvent::ReturnedToHand,
                Players::You,
            ) => " you control",
            (
                TriggerEvent::Dies
                | TriggerEvent::DiesTotalingPower
                | TriggerEvent::Leaves
                | TriggerEvent::LeavesWithoutDying
                | TriggerEvent::ReturnedToHand,
                Players::EachOpponent,
            ) => " your opponents control",
            _ => "",
        };
        let objects = self.noun(filter, kind).phrase_joined(kind, true, "and/or");
        Some(format!("{this}one or more {other}{objects}{whose}"))
    }

    /// The player a trigger is about, and whether the verb after takes an "s": "you",
    /// "an opponent", "a player".
    pub(in crate::render) fn trigger_player(&mut self, whose: Players) -> (String, bool) {
        match whose {
            Players::You => ("you".to_owned(), false),
            Players::EachOpponent => ("an opponent".to_owned(), true),
            Players::EachPlayer => ("a player".to_owned(), true),
            other @ (Players::Target(_)
            | Players::ControllerOf(_)
            | Players::OwnerOf(_)
            | Players::Enchanted
            | Players::DefendingPlayer
            | Players::GiftRecipient
            | Players::Chosen
            | Players::MostLife
            | Players::LeastLife
            | Players::Who(..)
            | Players::ThatPlayer
            | Players::SubgameNonwinners
            | Players::ClashOpponent
            | Players::Unable
            | Players::OpponentsUnable
            | Players::SacrificedThisWay
            | Players::LostLifeThisTurn
            | Players::TargetOrController(_)
            | Players::DamagedThisWay
            | Players::Unpaid
            | Players::WithNumber(_)
            | Players::DidntDiscard(_)
            | Players::DidntDiscardCount { .. }
            | Players::DealtCombatDamageByThisThisTurn
            | Players::AttackedByThisTurn(_)
            | Players::OpponentsWhoAttackedYou
            | Players::OpponentsWho(_)
            | Players::OpponentsControllingMore(_)
            | Players::EachOther(_)) => (self.player(other), true),
        }
    }

    /// "Whenever an opponent gains control of a permanent from you", or with any player gaining
    /// it, "when you lose control of that Equipment this turn"
    /// ([`Trigger::control_changes`]).
    pub(super) fn control_changes_text(&mut self, trigger: &Trigger, from: Players) -> String {
        let kind = Kind::Permanent;
        let (word, what) = match trigger.subject {
            Subject::Carried(filter) => (
                "when",
                format!("that {}", self.noun(filter, kind).singular(kind)),
            ),
            Subject::Another(filter) => (
                "whenever",
                format!("another {}", self.noun(filter, kind).singular(kind)),
            ),
            Subject::A(filter) => ("whenever", self.noun(filter, kind).indefinite(kind)),
            Subject::AttachedTo => ("whenever", self.attached_to()),
            Subject::This | Subject::ThisOr(_) | Subject::AttackingYouOrYourPlaneswalkers => {
                ("when", self.this.clone())
            }
        };
        let this_turn = if trigger.this_turn { " this turn" } else { "" };
        if trigger.whose == Players::EachPlayer {
            let (who, third) = self.trigger_player(from);
            let lose = if third { "loses" } else { "lose" };
            return format!("{word} {who} {lose} control of {what}{this_turn}");
        }
        let (who, third) = self.trigger_player(trigger.whose);
        let gain = if third { "gains" } else { "gain" };
        let from = if trigger.whose == Players::You && from == Players::EachOpponent {
            // "When you gain control" of it from any of the others.
            " from another player".to_owned()
        } else if from == Players::EachPlayer {
            String::new()
        } else {
            format!(" from {}", self.trigger_player(from).0)
        };
        format!("{word} {who} {gain} control of {what}{from}{this_turn}")
    }

    /// Whose step it is: "your upkeep", "each opponent's upkeep", "each end step", and for
    /// a delayed trigger "the next end step", "your next main phase" or "that turn's end step"
    /// (CR 603.7).
    pub(super) fn whose_step(&mut self, trigger: &Trigger, step: &str) -> String {
        if trigger.that_phase {
            return format!("that {step}");
        }
        if trigger.exact_turn {
            return format!("that turn's {step}");
        }
        if trigger.next_turn && trigger.whose == Players::You {
            return format!("the {step} on your next turn");
        }
        if trigger.next_turn {
            return format!("the next turn's {step}");
        }
        match (trigger.whose, trigger.delayed) {
            (Players::You, true) => format!("your next {step}"),
            (Players::EachPlayer, true) => format!("the next {step}"),
            // "Return that card ... under its owner's control at the beginning of that player's
            // next end step."
            (Players::OwnerOf(Objects::Carried), true) => format!("that player's next {step}"),
            (other, true) => format!("{} next {step}", self.possessive(other)),
            (Players::You, false) => format!("your {step}"),
            (Players::EachOpponent, false) => format!("each opponent's {step}"),
            (Players::EachPlayer, false) => format!("each {step}"),
            // "The upkeep of enchanted creature's controller", never two possessives.
            (other @ Players::ControllerOf(Objects::AttachedTo), false) => {
                format!("the {step} of {}", self.player(other))
            }
            (other, false) => format!("{} {step}", self.possessive(other)),
        }
    }
}

impl Ctx {
    /// When a triggered ability triggers: "when this creature enters", "whenever you cast a
    /// noncreature spell", "at the beginning of your upkeep"
    /// ([CR 603.2](https://yawgatog.com/resources/magic-rules/#R6032)).
    pub(in crate::render) fn trigger_text(&mut self, trigger: &Trigger) -> String {
        let text = self
            .you_and_or_becomes_target(trigger)
            .unwrap_or_else(|| self.event_text(trigger));
        let ends_with_turn = super::acting::says_this_turn(trigger.event);
        let attacks = matches!(trigger.event, TriggerEvent::PlayerAttacks(_));
        // A delayed attack trigger that happens once: "when you next attack this turn".
        if attacks && trigger.delayed && trigger.until.is_none() {
            let text =
                text.replacen("whenever ", "when ", 1)
                    .replacen(" attack", " next attack", 1);
            let duration = if trigger.this_turn { " this turn" } else { "" };
            return format!("{text}{duration}");
        }
        // "When you next activate an exhaust ability that isn't a mana ability this turn".
        if matches!(trigger.event, TriggerEvent::Acts(_))
            && trigger.delayed
            && trigger.until.is_none()
        {
            let text = text.replacen("whenever you ", "when you next ", 1);
            let duration = if trigger.this_turn { " this turn" } else { "" };
            return format!("{text}{duration}");
        }
        // One that lasts the turn: "whenever you cast a noncreature spell this turn".
        if ends_with_turn && trigger.until == Some(Duration::EndOfTurn) {
            return format!("{text} this turn");
        }
        text
    }

    /// The intervening condition of `trigger`, in words. A spell's trigger about itself counts
    /// that spell too: two or more spells cast this turn are "another spell".
    pub(super) fn intervening_condition(
        &mut self,
        trigger: &Trigger,
        condition: Condition,
    ) -> String {
        if trigger.event == TriggerEvent::Casts
            && matches!(trigger.subject, Subject::This)
            && condition == ANOTHER_SPELL_BESIDE_THIS
        {
            return "you've cast another spell this turn".to_owned();
        }
        self.condition(condition)
    }

    /// What a trigger about another object dying says when it works in the graveyard alone.
    pub(super) fn while_buried(&self, trigger: &Trigger) -> &'static str {
        let graveyard_alone = self.ability.is_some_and(|ability| {
            ability.zones().includes(ZoneSet::GRAVEYARD)
                && !ability.zones().contains(Zone::Battlefield)
        });
        if graveyard_alone
            && trigger.event == TriggerEvent::Dies
            && matches!(trigger.subject, Subject::A(_) | Subject::Another(_))
        {
            " while this card is in your graveyard"
        } else {
            ""
        }
    }
}

/// Your second spell of the turn or a later one, on your own turn.
pub(in crate::render) const LATER_SPELL_ON_YOUR_TURN: Condition = Condition::All(&[
    Condition::TurnOf(Players::You),
    Condition::Compare(
        Amount::Tally(Players::You, Tally::SpellsCast, Span::ThisTurn),
        Comparison::AtLeast,
        Amount::Fixed(2),
    ),
]);

/// Two or more spells cast this turn, as a spell asks it once it has been cast.
const ANOTHER_SPELL_BESIDE_THIS: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::SpellsCast, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(2),
);
