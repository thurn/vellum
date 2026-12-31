//! One of some objects, with its article: "a card exiled with this artifact", "a creature
//! they control".

use super::super::filters::{Kind, zone_name};
use super::super::words::list;
use super::super::{Attached, Ctx};
use crate::effect::{Amount, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;

impl Ctx {
    /// "Enchanted creature", "equipped creature", "fortified land"
    /// ([CR 303.4b](https://yawgatog.com/resources/magic-rules/#R3034b)): "The object or
    /// player an Aura is attached to is called enchanted."
    pub(in crate::render) fn attached_to(&self) -> String {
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
            Attached::Fortification => "fortified land".to_owned(),
            Attached::Neither => "the permanent it's attached to".to_owned(),
        }
    }

    pub(in crate::render) fn mana_value_above(&mut self, amount: Amount) -> String {
        if let Amount::Fixed(n) = amount {
            format!("with mana value {} or greater", u16::from(n) + 1)
        } else {
            format!("with mana value greater than {}", self.amount(amount))
        }
    }

    /// "A creature they control": one permanent of those the players control.
    fn one_controlled(&mut self, players: Players, filter: Filter) -> String {
        let noun = self.noun(filter, Kind::Permanent);
        let noun = noun.indefinite(Kind::Permanent);
        match players {
            Players::You => format!("{noun} you control"),
            Players::ThatPlayer => format!("{noun} they control"),
            Players::EachPlayer => format!("{noun} a player controls"),
            Players::EachOpponent => format!("{noun} an opponent controls"),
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
            | Players::Who(..)
            | Players::SubgameNonwinners
            | Players::ClashOpponent
            | Players::RightOfController
            | Players::NextSeated(..)
            | Players::OneOfChosen
            | Players::OtherChosen
            | Players::WhoChose(_)
            | Players::ChosenForCost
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
            | Players::EachOther(_)) => format!("{noun} {} controls", self.player(other)),
        }
    }

    /// "A creature that blocked or was blocked by it this turn".
    fn one_in_a_block_with(&mut self, creature: Objects) -> String {
        let who = self.objects(creature);
        format!("a creature that blocked or was blocked by {who} this turn")
    }

    /// One of the objects, with its article: "a card exiled with this artifact".
    #[allow(clippy::too_many_lines, reason = "one arm per kind of objects")]
    pub(in crate::render) fn one_of(&mut self, objects: Objects) -> String {
        match objects {
            Objects::ExiledWithThis => format!("a card exiled with {}", self.this),
            Objects::And(&first, &second)
                if let Some(said) = self.one_from_two_zones(first, second) =>
            {
                said
            }
            Objects::PutOntoBattlefieldWithThis | Objects::HostOfTarget(_) => {
                "that creature".to_owned()
            }
            Objects::Those if self.plural => "one of them".to_owned(),
            Objects::Convoked => "a creature that convoked it".to_owned(),
            Objects::BandedWith(&named) => {
                format!("a creature banded with {}", self.objects(named))
            }
            Objects::BlockedEarlierBy(&blockers) => {
                format!(
                    "a creature that was blocked by {} this combat",
                    self.objects(blockers)
                )
            }
            Objects::BlockedOrWasBlockedByThisTurn(&of) => self.one_in_a_block_with(of),
            Objects::BlockedThisTurnBy(&of) => {
                format!(
                    "a creature that was blocked by {} this turn",
                    self.objects(of)
                )
            }
            Objects::WasAttachedToThis(&filter) => {
                let noun = self
                    .noun(filter, Kind::Permanent)
                    .indefinite(Kind::Permanent);
                format!("{noun} that was attached to {}", self.this)
            }
            Objects::WasAttachedToTarget(target, &filter) => {
                let noun = self
                    .noun(filter, Kind::Permanent)
                    .indefinite(Kind::Permanent);
                let it = self.objects(Objects::Target(target));
                format!("{noun} that was attached to {it}")
            }
            Objects::OtherExiledWithThis => "the other".to_owned(),
            Objects::TopOfYourGraveyard(2..) => format!("one of {}", self.objects(objects)),
            Objects::DrawnThisTurn(&players) => {
                let whose = self.possessive(players);
                format!("a card in {whose} hand drawn this turn")
            }
            Objects::All { zone, filter } => {
                let kind = Kind::of_zone(zone);
                self.noun(filter, kind).indefinite(kind)
            }
            // A permanent is not a card "in" a player's battlefield.
            Objects::InZoneOf {
                zone: Zone::Battlefield,
                players,
                filter,
            } => self.one_controlled(*players, filter),
            Objects::InZoneOf {
                zone,
                players,
                filter,
            } => {
                let owner = self.possessive(*players);
                let noun = self.noun(filter, Kind::Card(None));
                format!(
                    "{} in {owner} {}",
                    noun.indefinite(Kind::Card(None)),
                    zone_name(zone)
                )
            }
            Objects::CardsIn { players, zones } => {
                let owner = self.possessive(*players);
                let names: Vec<String> = zones.iter().map(|&z| zone_name(z).to_owned()).collect();
                format!("a card in {owner} {}", list(&names, "or"))
            }
            Objects::Other(&Objects::All { zone, filter }) => {
                let kind = Kind::of_zone(zone);
                format!("another {}", self.noun(filter, kind).singular(kind))
            }
            Objects::Matching(objects, filter) => self.one_matching(*objects, filter),
            Objects::Other(_)
            | Objects::LastExiledCreatureWithThis
            | Objects::RevealedBy(_)
            | Objects::RevealedAsNamed
            | Objects::LibraryTop { .. }
            | Objects::LibraryBottom { .. }
            | Objects::AllButLibraryBottom { .. }
            | Objects::TopOfYourGraveyard(_)
            | Objects::GraveyardTop { .. }
            | Objects::GraveyardBottom(_)
            | Objects::ExceptThose(_)
            | Objects::ExceptThoseOf(..)
            | Objects::Everywhere(_)
            | Objects::This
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
            | Objects::Carried
            | Objects::CarriedPart(_)
            | Objects::CarriedYouControl
            | Objects::ChosenPermanent
            | Objects::Pair
            | Objects::And(..)
            | Objects::AssimilatedWithThis
            | Objects::DiedThisTurnDamagedByThis
            | Objects::NotedByThisStill(_)
            | Objects::Paid(_) => self.objects(objects),
        }
    }

    /// "A nonland card from that player's graveyard or hand": one pick among the cards of two
    /// zones of the same players that pass one filter. `None` for any other two sets.
    fn one_from_two_zones(&mut self, first: Objects, second: Objects) -> Option<String> {
        let (
            Objects::InZoneOf {
                zone: first,
                players,
                filter,
            },
            Objects::InZoneOf {
                zone: second,
                players: others,
                filter: other,
            },
        ) = (first, second)
        else {
            return None;
        };
        if players != others || filter != other || [first, second].contains(&Zone::Battlefield) {
            return None;
        }
        let owner = self.possessive(*players);
        let kind = Kind::Card(None);
        let card = self.noun(filter, kind).indefinite(kind);
        let (first, second) = (zone_name(first), zone_name(second));
        Some(format!("{card} from {owner} {first} or {second}"))
    }

    fn one_matching(&mut self, objects: Objects, filter: Filter) -> String {
        match objects {
            // "A creature card put into a graveyard this way".
            Objects::DestroyedBySpell => {
                let card = Kind::Card(None);
                let noun = self.noun(filter, card).indefinite(card);
                format!("{noun} put into a graveyard this way")
            }
            // "A creature card exiled with Koh".
            Objects::ExiledWithThis => {
                let kind = Kind::Card(None);
                format!(
                    "{} exiled with {}",
                    self.noun(filter, kind).indefinite(kind),
                    self.this
                )
            }
            Objects::ExiledThisWay => {
                let kind = Kind::Card(None);
                let noun = self.noun(filter, kind).indefinite(kind);
                format!("{noun} exiled this way")
            }
            Objects::ExiledForThisCost => {
                let kind = Kind::Card(None);
                let noun = self.noun(filter, kind).indefinite(kind);
                format!("{noun} exiled")
            }
            Objects::PutIntoGraveyardThisWay => {
                let kind = Kind::Card(None);
                let noun = self.noun(filter, kind).indefinite(kind);
                format!("{noun} put into your graveyard this way")
            }
            // "A creature card from among the top ten cards of your library".
            _ => {
                let kind = Kind::of_matching(objects);
                let noun = self.noun(filter, kind).indefinite(kind);
                format!("{noun} from among {}", self.objects(objects))
            }
        }
    }
}
