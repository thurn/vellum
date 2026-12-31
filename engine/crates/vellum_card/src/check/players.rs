//! Validate player expressions against the ability that uses them.

use crate::effect::{Objects, Players};
use crate::target::TargetKind;

use super::{Checked, Malformed, Scope, both};

/// Whether `ability` is one to "Activate only if this creature is attacking".
const fn activated_while_attacking(ability: &crate::Ability) -> bool {
    matches!(ability.kind(), crate::AbilityKind::Activated)
        && matches!(ability.condition(), Some(condition) if requires_attacking(condition))
}

/// Whether `condition` holds only while this object is attacking.
#[allow(
    clippy::wildcard_enum_match_arm,
    reason = "only these two conditions can say it"
)]
const fn requires_attacking(condition: &crate::Condition) -> bool {
    match condition {
        crate::Condition::Is(Objects::This, crate::Filter::Attacking) => true,
        crate::Condition::All(parts) => {
            let mut i = 0;
            while i < parts.len() {
                if requires_attacking(&parts[i]) {
                    return true;
                }
                i += 1;
            }
            false
        }
        _ => false,
    }
}

impl Scope<'_> {
    #[allow(clippy::too_many_lines, reason = "one arm per Players variant")]
    pub(super) const fn players(self, players: &Players) -> Checked {
        match players {
            Players::Enchanted
            | Players::Chosen
            | Players::YouAndChosen
            | Players::OneOfChosen
            | Players::OtherChosen
            | Players::WhoChose(_)
            | Players::ChosenForCost
            | Players::ModeChooser
            | Players::GiftRecipient
                if self.casting() =>
            {
                Err(Malformed::CastCondition)
            }
            Players::You
            | Players::EachOpponent
            | Players::EachPlayer
            | Players::Enchanted
            | Players::SubgameNonwinners
            | Players::ClashOpponent
            | Players::RightOfController
            | Players::OneOfChosen
            | Players::OtherChosen
            | Players::WhoChose(_)
            | Players::ChosenForCost
            | Players::YouAndChosen
            | Players::Unable
            | Players::OpponentsUnable
            | Players::SacrificedThisWay
            | Players::DamagedThisWay
            | Players::Unpaid
            | Players::HighestRollers
            | Players::WithNumber(
                crate::NumberRank::Highest
                | crate::NumberRank::NotLowest
                | crate::NumberRank::ChoseFirst
                | crate::NumberRank::Chose(_),
            )
            | Players::DidntDiscard(_)
            | Players::DidntDiscardCount { .. }
            | Players::GiftRecipient
            | Players::Chosen
            | Players::MostLife
            | Players::NotedInDraft(_)
            | Players::LeastLife
            | Players::AttackedThisTurn
            | Players::OpponentsControllingMore(_)
            | Players::LostLifeThisTurn => Ok(()),
            Players::ModeChooser if self.by_mode_chooser => Ok(()),
            Players::ModeChooser => Err(Malformed::NotYet(
                "the opponent who chose the mode outside a mode of a spell that an opponent chooses",
            )),
            Players::WithNumber(crate::NumberRank::NoVotes)
                if matches!(self.voted_for, crate::effect::VotedFor::Players) =>
            {
                Ok(())
            }
            Players::WithNumber(crate::NumberRank::NoVotes) => Err(Malformed::NotYet(
                "NumberRank::NoVotes outside what a vote for players does",
            )),
            Players::ControllerWhenBlockedBy { attacker, blocker } => {
                both(self.objects(attacker), self.objects(blocker))
            }
            // Only an ability that triggered once for all of them carries them. What it carries
            // takes the place of the controller of the sources, whom its targets would read, and
            // is added to while the event goes on, so it must have triggered on each such event.
            Players::DamagedOpponents => match self.ability.trigger() {
                Some(trigger)
                    if trigger.names_damaged_players()
                        && self.ability.targets().is_empty()
                        && self.ability.condition().is_none()
                        && matches!(self.ability.limit(), crate::Limit::None) =>
                {
                    Ok(())
                }
                _ => Err(Malformed::NotYet(
                    "the damaged opponents of anything but a trigger on sources damaging players, with no target, condition or limit",
                )),
            },
            // Only an ability that triggered as players finished voting carries their votes.
            Players::VotingWithYou(_) => match self.ability.trigger() {
                Some(trigger) if matches!(trigger.event, crate::TriggerEvent::VotingFinished) => {
                    Ok(())
                }
                _ => Err(Malformed::NotYet(
                    "the opponents who voted with you other than as players finish voting",
                )),
            },
            Players::TargetOrController(target) => match self.target(*target) {
                Some(kind) if kind.permanent_or_player() => Ok(()),
                _ => Err(Malformed::Target),
            },
            Players::Who(
                Players::EachPlayer,
                crate::Condition::DamageHistory(crate::PlayerDamage::ControlledLastSpell(spells)),
            ) => self.filter(spells),
            Players::NextSeated(of, _) => self.players(of),
            Players::Who(of, c) => both(self.players(of), self.condition(c)),
            Players::DealtCombatDamageByThisThisTurn => Err(Malformed::NotYet(
                "the players dealt combat damage by this other than as whose permanents",
            )),
            Players::AttackedByThisTurn(objects @ Objects::This) if !self.casting() => {
                self.objects(objects)
            }
            // Only the source of an ability keeps its last-known information for it.
            Players::AttackedByThisTurn(_) => Err(Malformed::NotYet(
                "Players::AttackedByThisTurn of anything but Objects::This",
            )),
            Players::OpponentsWhoAttackedYou => Err(Malformed::NotYet(
                "the opponents who attacked you other than as those a static ability keeps from casting",
            )),
            Players::OpponentsWho(_) => Err(Malformed::NotYet(
                "the opponents who did something this turn other than in a static rule change",
            )),
            Players::ControllingMostPermanents => Err(Malformed::NotYet(
                "the player who controls the most permanents other than in a static rule change",
            )),
            Players::Target(target) | Players::YouAndTarget(target) => match self.target(*target) {
                Some(
                    TargetKind::Player
                    | TargetKind::PermanentOrPlayer
                    | TargetKind::PermanentOrOpponent
                    | TargetKind::DamagedPermanentOrPlayer,
                ) => Ok(()),
                Some(
                    TargetKind::Permanent
                    | TargetKind::Spell
                    | TargetKind::SpellOrPermanent
                    | TargetKind::ExiledCard
                    | TargetKind::PermanentOrExiledCard
                    | TargetKind::AnteCard
                    | TargetKind::GraveyardCard
                    | TargetKind::GraveyardOrExiledCard
                    | TargetKind::PermanentOrGraveyardCard
                    | TargetKind::SpellPermanentOrGraveyardCard
                    | TargetKind::Ability
                    | TargetKind::ActivatedAbility
                    | TargetKind::LoyaltyAbility
                    | TargetKind::TriggeredAbility
                    | TargetKind::SpellOrTriggeredAbility
                    | TargetKind::SpellOrAbility,
                )
                | None => Err(Malformed::Target),
            },
            Players::ControllerOf(Objects::TriggeredOn)
            | Players::OpponentsOfController(Objects::TriggeredOn) => {
                self.objects(&Objects::TriggeredOn)
            }
            // The controller of what the source is attached to is kept after an instruction
            // destroyed it, as the permanent last was (see CR 608.2h). Once the source itself has
            // left, nothing names a permanent it was attached to that is still there.
            Players::ControllerOf(Objects::AttachedTo) => both(
                self.kept(&Objects::This),
                self.objects(&Objects::AttachedTo),
            ),
            Players::ControllerOf(objects)
            | Players::OpponentsOfController(objects)
            | Players::OwnerOf(objects) => both(self.kept(objects), self.objects(objects)),
            Players::EachOther(players) | Players::YouAnd(players) => self.players(players),
            Players::YouAndThatPlayer => self.players(&Players::ThatPlayer),
            Players::YouAndDefendingPlayer => self.players(&Players::DefendingPlayer),
            Players::YouAndAttacked => match self.ability.trigger() {
                Some(trigger) if trigger.records_attacked_players() => Ok(()),
                _ => Err(Malformed::ThatPlayer),
            },
            Players::ThatPlayer if self.for_a_player => Ok(()),
            // The player who tapped the permanent for mana.
            Players::ThatPlayer if self.ability.after_added_mana().is_some() => Ok(()),
            Players::ThatPlayer => match self.ability.trigger() {
                Some(trigger) if trigger.names_a_player() => Ok(()),
                // "Whenever a creature enchanted player controls enters, that player loses 1 life"
                // records the enchanted player, and "a land an opponent controls enters" the opponent
                // who controlled it then. Of any player's, "whenever a token enters", it is the
                // player who controlled the permanent as it entered. "One or more" that enter
                // together name no player, and neither does "when this enters".
                Some(trigger)
                    if matches!(trigger.event, crate::TriggerEvent::Enters)
                        && (matches!(
                            trigger.whose,
                            Players::Enchanted | Players::EachOpponent
                        ) || matches!(trigger.whose, Players::EachPlayer)
                            && !matches!(trigger.subject, crate::Subject::This)
                            && !trigger.batched
                            && trigger.alternative.is_none()) =>
                {
                    Ok(())
                }
                // A reflexive ability keeps the player of the ability that made it: "that
                // player controls" after "when you do", and "that source's controller" in
                // "when damage is prevented this way".
                Some(trigger) if matches!(trigger.event, crate::TriggerEvent::Reflexive) => Ok(()),
                // "That permanent or player": the target of the spell that offers the action.
                Some(trigger) if trigger.is_paid_action() => Ok(()),
                _ => Err(Malformed::ThatPlayer),
            },
            Players::DefendingPlayer if self.of_each_attacker => Ok(()),
            Players::DefendingPlayer => match (self.ability.trigger(), self.ability.rule()) {
                (Some(trigger), _)
                    if trigger.records_defending_player()
                        || trigger.finds_defending_player()
                        || trigger.is_about_the_attacked_player() =>
                {
                    Ok(())
                }
                // "Can't be blocked as long as defending player controls an artifact": only the
                // condition is read for the player this creature attacks.
                (None, Some(rule))
                    if matches!(self.part, super::Part::Condition)
                        && rule.what.is_of_its_own_attack() =>
                {
                    Ok(())
                }
                // "This creature can attack players who attacked you during their last turn as
                // though it didn't have defender": both the rule and its condition are read for
                // each defending player individually (see CR 508.1c).
                (None, Some(rule))
                    if matches!(rule.what, crate::Governed::AttackDespiteDefenderAgainst(_)) =>
                {
                    Ok(())
                }
                // "Creatures can't attack a player unless that player cast a spell ... during their
                // last turn": the condition is read for each player who could be attacked (see
                // CR 508.1c).
                (None, Some(rule))
                    if matches!(self.part, super::Part::Condition)
                        && matches!(rule.players, Players::EachPlayer)
                        && matches!(rule.what, crate::Governed::PlayerBeAttacked) =>
                {
                    Ok(())
                }
                // "As long as this creature is attacking, defending player can't cast spells":
                // the players of the rule itself, read for the player this creature attacks.
                (None, Some(rule))
                    if matches!(players, Players::DefendingPlayer)
                        && matches!(rule.players, Players::DefendingPlayer)
                        && matches!(rule.what, crate::Governed::CastSpells(_)) =>
                {
                    Ok(())
                }
                // "Target creature defending player controls" of an ability to activate only
                // while this creature is attacking (see CR 508.5). Its effect is not read for
                // that player, who can't be found there once the creature has left combat.
                (None, None)
                    if matches!(self.part, super::Part::Targets)
                        && activated_while_attacking(self.ability) =>
                {
                    Ok(())
                }
                (None, None) if matches!(self.part, super::Part::AttackingSize) => Ok(()),
                _ => Err(Malformed::DefendingPlayer),
            },
        }
    }

    /// An amount that a characteristic-defining ability gives as power or toughness. "As long as
    /// this creature is attacking, its power and toughness are each equal to the number of Forests
    /// defending player controls" reads the player this creature attacks (see CR 508.5), and only
    /// in the amount it has while attacking.
    #[expect(
        clippy::wildcard_enum_match_arm,
        reason = "every other amount is read one way"
    )]
    pub(super) const fn defined_size(self, amount: &crate::Amount) -> Checked {
        match amount {
            crate::Amount::If {
                condition: condition @ crate::Condition::Is(Objects::This, crate::Filter::Attacking),
                then,
                otherwise,
            } => {
                let attacking = Self {
                    part: super::Part::AttackingSize,
                    ..self
                };
                super::both(
                    self.condition(condition),
                    super::both(attacking.amount(then), self.amount(otherwise)),
                )
            }
            _ => self.amount(amount),
        }
    }

    /// A modification that `layer`, of a static ability, gives. "As long as this creature is
    /// attacking, it gets +X/+0, where X is the number of lands defending player controls" reads
    /// the player this creature attacks (see CR 508.5), so a bonus to this creature alone may
    /// count for that player where `layer` applies only while it attacks.
    pub(super) const fn static_modification(
        self,
        layer: &crate::LayerSpec,
        modification: &crate::Modification,
    ) -> Checked {
        let part = match (modification, &layer.affected, &layer.condition) {
            (crate::Modification::ModifyPtBy { .. }, Objects::This, Some(condition))
                if requires_attacking(condition) =>
            {
                super::Part::AttackingSize
            }
            _ => self.part,
        };
        Self { part, ..self }.modification(modification)
    }

    /// The check of an amount that a size has while `condition` holds. "If that creature is
    /// attacking, X is the number of snow lands defending player controls", of a static ability that
    /// changes the size of the creature its permanent is attached to, reads the player which that
    /// creature attacks (see CR 508.5).
    pub(super) const fn while_host_attacks(self, condition: &crate::Condition) -> Self {
        if let Some(crate::LayerSpec {
            affected: Objects::AttachedTo,
            ..
        }) = self.ability.layer()
            && let crate::Condition::Is(Objects::AttachedTo, crate::Filter::Attacking) = condition
        {
            Self {
                part: super::Part::AttackingSize,
                ..self
            }
        } else {
            self
        }
    }

    /// "Enters with a counter on it for each time it was kicked" counts the payments of the
    /// face's kicker or multikicker costs, so it needs one.
    pub(super) const fn kicked_counters(self) -> Checked {
        if self.face.counts_kicks() {
            Ok(())
        } else {
            Err(Malformed::EntersWith)
        }
    }

    /// Madness's discard ([`crate::Ability::madness`]) works in the hand, and its face lists
    /// the madness cost the card is cast for ([`crate::CastingOption::Madness`]), which
    /// supplies the cast.
    pub(super) const fn madness(self) -> Checked {
        if !self.ability.zones().contains(crate::Zone::Hand) {
            return Err(Malformed::Paid);
        }
        let mut i = 0;
        while i < self.face.casting.len() {
            if matches!(
                self.face.casting[i],
                crate::CastingOption::Madness(_) | crate::CastingOption::MadnessPaying { .. }
            ) {
                return Ok(());
            }
            i += 1;
        }
        Err(Malformed::Paid)
    }
}
