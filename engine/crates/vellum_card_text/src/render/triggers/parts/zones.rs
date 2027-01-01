//! The wording of triggers on a card going to a library, to exile or to a graveyard.

use super::{Ctx, Kind, Players, Subject, Trigger, TriggerEvent, Zone, ZoneSet, words, zone_name};

impl Ctx {
    /// "Whenever one or more cards are put into a library from anywhere"
    /// ([`TriggerEvent::PutIntoLibrary`]).
    pub(in super::super) fn put_into_library_text(&mut self, trigger: &Trigger) -> String {
        let library = if trigger.whose == Players::EachPlayer {
            "a library".to_owned()
        } else {
            format!("{} library", self.zone_owner(trigger.whose))
        };
        if trigger.batched {
            let cards = self
                .batched_subject(trigger, Kind::Card(None))
                .unwrap_or_else(|| "one or more cards".to_owned());
            format!("whenever {cards} are put into {library} from anywhere")
        } else {
            let card = match trigger.subject {
                Subject::A(filter) | Subject::Another(filter) => self
                    .noun(filter, Kind::Card(None))
                    .indefinite(Kind::Card(None)),
                _ => "a card".to_owned(),
            };
            format!("whenever {card} is put into {library} from anywhere")
        }
    }

    /// "Whenever your commander is put into the command zone from anywhere"
    /// ([`TriggerEvent::PutIntoCommandZone`]).
    pub(in super::super) fn put_into_command_zone_text(&mut self, trigger: &Trigger) -> String {
        let card = match trigger.subject {
            Subject::A(crate::Filter::YOUR_COMMANDER_CARD) => "your commander".to_owned(),
            Subject::A(filter) | Subject::Another(filter) => self
                .noun(filter, Kind::Card(None))
                .indefinite(Kind::Card(None)),
            _ => "a card".to_owned(),
        };
        format!("whenever {card} is put into the command zone from anywhere")
    }

    /// "Whenever one or more cards are put into exile from graveyards and/or the battlefield"
    /// or "from your library and/or your graveyard" ([`TriggerEvent::PutIntoExile`]).
    pub(in super::super) fn exile_trigger_text(
        &mut self,
        trigger: &Trigger,
        from: ZoneSet,
    ) -> String {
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
    pub(in super::super) fn exile_of_either_text(
        &mut self,
        trigger: &Trigger,
        from: ZoneSet,
    ) -> String {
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
    pub(in super::super) fn graveyard_trigger_text(&mut self, trigger: &Trigger) -> String {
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
                    | Players::YouAndTarget(_)
                    | Players::ControllerOf(_)
                    | Players::OpponentsOfController(_)
                    | Players::OwnerOf(_)
                    | Players::Enchanted
                    | Players::DefendingPlayer
                    | Players::ModeChooser
                    | Players::GiftRecipient
                    | Players::Chosen
                    | Players::MostLife
                    | Players::NotedInDraft(_)
                    | Players::LeastLife
                    | Players::EachTeammate
                    | Players::Who(..)
                    | Players::ThatPlayer
                    | Players::SubgameNonwinners
                    | Players::ClashOpponent
                    | Players::RightOfController
                    | Players::NextSeated(..)
                    | Players::OneOfChosen
                    | Players::OtherChosen
                    | Players::ChosenForCost
                    | Players::WhoChose(_)
                    | Players::YouAndChosen
                    | Players::YouAndThatPlayer
                    | Players::YouAndDefendingPlayer
                    | Players::YouAndAttacked
                    | Players::Unable
                    | Players::OpponentsUnable
                    | Players::SacrificedThisWay
                    | Players::AttackedThisTurn
                    | Players::ControllerWhenBlockedBy { .. }
                    | Players::LostLifeThisTurn
                    | Players::TargetOrController(_)
                    | Players::DamagedOpponents
                    | Players::VotingWithYou(_)
                    | Players::YouAnd(_)
                    | Players::DamagedThisWay
                    | Players::Unpaid
                    | Players::HighestRollers
                    | Players::WithNumber(_)
                    | Players::DidntDiscard(_)
                    | Players::DidntDiscardCount { .. }
                    | Players::DealtCombatDamageByThisThisTurn
                    | Players::AttackedByThisTurn(_)
                    | Players::OpponentsWhoAttackedYou
                    | Players::OpponentsWho(_)
                    | Players::OpponentsControllingMore(_)
                    | Players::ControllingMostPermanents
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
                words::list(&zones.iter().map(origin).collect::<Vec<_>>(), "or")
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
    pub(in crate::render) fn batched_subject(
        &mut self,
        trigger: &Trigger,
        kind: Kind,
    ) -> Option<String> {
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
        // Only one player attacks, so "one or more creatures an opponent controls attack you".
        let objects = if trigger.event == TriggerEvent::AttacksAndIsntBlocked {
            objects.replace("your opponents control", "an opponent controls")
        } else {
            objects
        };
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
            | Players::YouAndTarget(_)
            | Players::ControllerOf(_)
            | Players::OpponentsOfController(_)
            | Players::OwnerOf(_)
            | Players::Enchanted
            | Players::DefendingPlayer
            | Players::ModeChooser
            | Players::GiftRecipient
            | Players::Chosen
            | Players::MostLife
            | Players::NotedInDraft(_)
            | Players::LeastLife
            | Players::EachTeammate
            | Players::Who(..)
            | Players::ThatPlayer
            | Players::SubgameNonwinners
            | Players::ClashOpponent
            | Players::RightOfController
            | Players::NextSeated(..)
            | Players::OneOfChosen
            | Players::OtherChosen
            | Players::ChosenForCost
            | Players::WhoChose(_)
            | Players::YouAndChosen
            | Players::YouAndThatPlayer
            | Players::YouAndDefendingPlayer
            | Players::YouAndAttacked
            | Players::Unable
            | Players::OpponentsUnable
            | Players::SacrificedThisWay
            | Players::AttackedThisTurn
            | Players::ControllerWhenBlockedBy { .. }
            | Players::LostLifeThisTurn
            | Players::TargetOrController(_)
            | Players::DamagedOpponents
            | Players::VotingWithYou(_)
            | Players::YouAnd(_)
            | Players::DamagedThisWay
            | Players::Unpaid
            | Players::HighestRollers
            | Players::WithNumber(_)
            | Players::DidntDiscard(_)
            | Players::DidntDiscardCount { .. }
            | Players::DealtCombatDamageByThisThisTurn
            | Players::AttackedByThisTurn(_)
            | Players::OpponentsWhoAttackedYou
            | Players::OpponentsWho(_)
            | Players::OpponentsControllingMore(_)
            | Players::ControllingMostPermanents
            | Players::EachOther(_)) => (self.player(other), true),
        }
    }
}
