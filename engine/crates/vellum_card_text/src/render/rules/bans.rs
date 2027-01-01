//! The words of rules that stop players from activating abilities or countering spells.

use super::super::Ctx;
use super::super::filters::Kind;
use super::clauses::{abilities_of, only_on_own_turn};
use crate::continuous::{AbilitySources, Governed, RuleChange, When};
use crate::effect::{Objects, Players};
use crate::ids::Zone;

impl Ctx {
    /// "[Players] can't activate abilities of artifacts": a rule about activating the abilities of
    /// `sources`.
    pub(super) fn activation_ban(
        &mut self,
        rule: &RuleChange,
        sources: AbilitySources,
        mana_abilities: bool,
        who: &str,
    ) -> String {
        match (sources, mana_abilities) {
            // Of the abilities, not of who would activate them.
            (AbilitySources::Named(_), _) => {
                let sources = "activated abilities of sources with the chosen name";
                abilities_of(sources, rule.when, mana_abilities)
            }
            // "Activated abilities of artifacts can't be activated."
            (AbilitySources::Matching(filter), _) => {
                let permanents = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
                // "Your opponents can't ... activate abilities of artifacts, creatures, or
                // enchantments": the ban is on those players, whoever controls the source.
                if rule.players == Players::EachOpponent
                    && rule.when == When::Never
                    && mana_abilities
                {
                    let permanents = permanents.replace(", and ", ", or ");
                    return format!("{who} can't activate abilities of {permanents}");
                }
                let sources = format!("activated abilities of {permanents}");
                abilities_of(&sources, rule.when, mana_abilities)
            }
            (AbilitySources::InZone(zone), true) if rule.when == When::Never => {
                let zone = crate::render::ability_costs::cards_in(zone);
                format!("{who} can't activate abilities of {zone}")
            }
            (AbilitySources::Any, true) if rule.when == When::Never => {
                format!("{who} can't activate abilities")
            }
            (AbilitySources::Any, true) if rule.when == When::OnlyOnOwnTurn => {
                only_on_own_turn(rule.players, who, "activate abilities")
            }
            (AbilitySources::Any, false) if rule.when == When::Never => {
                format!("{who} can't activate abilities that aren't mana abilities")
            }
            (
                sources @ (AbilitySources::Others(_)
                | AbilitySources::AttachedTo
                | AbilitySources::GraveyardMatching(_)
                | AbilitySources::InZone(_)
                | AbilitySources::ChosenPermanent
                | AbilitySources::Any
                | AbilitySources::PowerUp),
                _,
            ) => {
                let sources = self.activated_abilities_of(sources, who);
                abilities_of(&sources, rule.when, mana_abilities)
            }
        }
    }

    /// "[Spells] can't be countered by [spells]".
    pub(super) fn uncounterable(
        &mut self,
        rule: &RuleChange,
        objects: Objects,
        who: &str,
    ) -> String {
        let spells = if let Objects::All {
            zone: Zone::Stack,
            filter,
        } = objects
        {
            let noun = self.noun(filter, Kind::Spell).plural(Kind::Spell);
            match rule.players {
                Players::You => format!("{noun} you control"),
                Players::EachPlayer => noun,
                Players::EachOpponent => format!("{noun} your opponents control"),
                Players::Target(_)
                | Players::YouAndTarget(_)
                | Players::ControllerOf(_)
                | Players::OpponentsOfController(_)
                | Players::OwnerOf(_)
                | Players::ThatPlayer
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
                | Players::EachOther(_)
                | Players::Enchanted
                | Players::DefendingPlayer
                | Players::ModeChooser
                | Players::GiftRecipient
                | Players::Chosen
                | Players::MostLife
                | Players::NotedInDraft(_)
                | Players::LeastLife
                | Players::EachTeammate
                | Players::Who(..) => format!("{noun} {who} controls"),
            }
        } else {
            self.objects(objects)
        };
        let by = if let Governed::CounterBy { by, .. } = rule.what {
            let noun = self.noun(by, Kind::Spell).plural(Kind::Spell);
            format!(" by {noun}")
        } else {
            String::new()
        };
        match rule.when {
            When::Never => format!("{spells} can't be countered{by}"),
            When::OnlyAsSorcery
            | When::OnlyOnOwnTurn
            | When::AsInstant
            | When::AsUsual
            | When::Optionally => {
                format!("{spells} can be countered only at a changed time")
            }
        }
    }
}
