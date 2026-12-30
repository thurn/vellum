//! Validate player and amount expressions against the ability that uses them.

use crate::effect::{Amount, Comparison, Objects, Players};
use crate::ids::ZoneSet;
use crate::target::TargetKind;
use crate::trigger::{Act, Acts, Subject, Trigger, TriggerEvent};

use super::{Checked, Malformed, Scope, Those, both, departed};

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
            | Players::YouAndChosen
            | Players::Unable
            | Players::OpponentsUnable
            | Players::SacrificedThisWay
            | Players::DamagedThisWay
            | Players::Unpaid
            | Players::WithNumber(_)
            | Players::DidntDiscard(_)
            | Players::DidntDiscardCount { .. }
            | Players::GiftRecipient
            | Players::Chosen
            | Players::MostLife
            | Players::LeastLife
            | Players::LostLifeThisTurn => Ok(()),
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
            Players::OpponentsControllingMore(_) => Err(Malformed::NotYet(
                "the opponents who control more than you other than in a static rule change",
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
            Players::ControllerOf(objects)
            | Players::OpponentsOfController(objects)
            | Players::OwnerOf(objects) => both(self.kept(objects), self.objects(objects)),
            Players::EachOther(players) | Players::YouAnd(players) => self.players(players),
            Players::YouAndThatPlayer => self.players(&Players::ThatPlayer),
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
                // who controlled it then. An entry otherwise names no player.
                Some(trigger)
                    if matches!(trigger.event, crate::TriggerEvent::Enters)
                        && matches!(trigger.whose, Players::Enchanted | Players::EachOpponent) =>
                {
                    Ok(())
                }
                // A reflexive ability keeps the player of the ability that made it: "that
                // player controls" after "when you do", and "that source's controller" in
                // "when damage is prevented this way".
                Some(trigger) if matches!(trigger.event, crate::TriggerEvent::Reflexive) => Ok(()),
                _ => Err(Malformed::ThatPlayer),
            },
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
                _ => Err(Malformed::DefendingPlayer),
            },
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
            if matches!(self.face.casting[i], crate::CastingOption::Madness(_)) {
                return Ok(());
            }
            i += 1;
        }
        Err(Malformed::Paid)
    }

    #[allow(clippy::too_many_lines, reason = "one arm per amount")]
    pub(super) const fn amount(self, amount: &Amount) -> Checked {
        match amount {
            Amount::Devoured(_)
            | Amount::DevouredMatching(..)
            | Amount::TimesMutated(_)
            | Amount::CastsOfCommander(_)
            | Amount::SacrificedForSpell
            | Amount::TimesKicked
            | Amount::TimesKickedOf(_)
            | Amount::CrewersThisTurn
            | Amount::DamageTakenThisTurn(_)
            | Amount::DamageTakenFromThisTurn { .. }
            | Amount::DamageBySourceThisTurn(_)
            | Amount::AttacksThisTurn(_)
            | Amount::DamageDealtByThisToPlayerThisTurn(_)
            | Amount::AsCast(_)
            | Amount::ColorsSpent
            | Amount::ColorsSpentOf(_)
            | Amount::ActivationColorsSpent
            | Amount::ActivationManaFrom(_)
            | Amount::ManaSpentFrom { .. }
            | Amount::ManaSpentFromType { .. }
            | Amount::SnowManaSpent
            | Amount::UpkeepManaSpent(_)
            | Amount::X
            | Amount::TwoToTheX
            | Amount::ChosenNumber
                if self.casting() =>
            {
                Err(Malformed::CastCondition)
            }
            // What was spent of one color is remembered by the spell and the permanent it
            // becomes, and read of no other object.
            Amount::ColorSpent(Objects::This, _)
                if !self.casting()
                    && (self.ability.replacement().is_some()
                        || matches!(
                            self.ability.trigger(),
                            Some(Trigger {
                                event: TriggerEvent::Enters,
                                subject: Subject::This,
                                ..
                            })
                        )) =>
            {
                Ok(())
            }
            Amount::ColorSpent(..) => Err(Malformed::NotYet(
                "Amount::ColorSpent outside the object's own entering",
            )),
            Amount::UpkeepManaSpent(_)
                if !self.casting()
                    && matches!(
                        self.ability.trigger(),
                        Some(Trigger {
                            event: TriggerEvent::CumulativeUpkeepPaid,
                            ..
                        })
                    ) =>
            {
                Ok(())
            }
            Amount::UpkeepManaSpent(_) => Err(Malformed::NotYet(
                "Amount::UpkeepManaSpent outside a cumulative upkeep paid trigger",
            )),
            Amount::DestroyedMatching(filter) | Amount::PowerExiledMatching(filter) => {
                self.left_kind(filter)
            }
            // Only a permanent's own memo says what it devoured.
            Amount::Fixed(_)
            | Amount::PermanentAndSpellColorsThisTurn
            | Amount::CrewersThisTurn
            | Amount::X
            | Amount::TwoToTheX
            | Amount::ChosenNumber
            | Amount::ThatMany
            | Amount::CountersPaid
            | Amount::TotalPowerPaid
            | Amount::KeptOnTop
            | Amount::NontokensExiledThisWay
            | Amount::DestroyedThisWay
            | Amount::ManaValueDestroyed
            | Amount::ColorsSpent
            | Amount::Devoured(Objects::This)
            | Amount::DevouredMatching(Objects::This, _)
            | Amount::CreatureTypesOf(Objects::Those)
            | Amount::PlayersLost => Ok(()),
            Amount::ActivationColorsSpent | Amount::ActivationManaFrom(_)
                if matches!(self.ability.kind(), crate::AbilityKind::Activated) =>
            {
                Ok(())
            }
            Amount::ActivationColorsSpent | Amount::ActivationManaFrom(_) => {
                Err(Malformed::NotYet(
                    "Amount::ActivationColorsSpent or Amount::ActivationManaFrom outside an activated ability",
                ))
            }
            Amount::PlayersAttacked => match self.ability.trigger() {
                Some(Trigger {
                    event: TriggerEvent::Attacks,
                    ..
                }) => Ok(()),
                _ => Err(Malformed::NotYet(
                    "Amount::PlayersAttacked outside an attack trigger",
                )),
            },
            // "For each time it was kicked" counts the payments of the face's kicker or
            // multikicker costs, and squad's trigger those of its squad cost.
            Amount::TimesKicked if self.face.counts_kicks() => Ok(()),
            Amount::TimesKicked => Err(Malformed::Paid),
            Amount::SacrificedForSpell => Err(Malformed::NotYet(
                "Amount::SacrificedForSpell outside the counters a permanent enters with",
            )),
            // "The number of times that spell was kicked" is read of the spell on the stack, or
            // from the row kept as it left.
            Amount::TimesKickedOf(Objects::TriggeredOn)
                if matches!(
                    self.ability.trigger(),
                    Some(Trigger {
                        event: TriggerEvent::Casts,
                        ..
                    })
                ) =>
            {
                Ok(())
            }
            Amount::TimesKickedOf(_) => Err(Malformed::NotYet(
                "Amount::TimesKickedOf of anything but the spell a cast trigger is about",
            )),
            // Of an object that may have left its zone, nothing keeps the creature types yet.
            Amount::CreatureTypesOf(_) => Err(Malformed::NotYet(
                "Amount::CreatureTypesOf of anything but the permanents a static ability affects",
            )),
            // What was spent is remembered by the spell and the permanent it becomes, and an
            // ability that triggers as that enters carries the number on the stack.
            Amount::ManaSpentFrom {
                objects: Objects::This,
                ..
            }
            | Amount::ManaSpentFromType {
                objects: Objects::This,
                ..
            }
            | Amount::SnowManaSpent
                if matches!(self.ability.kind(), crate::AbilityKind::Spell)
                    || self.ability.triggers_as_this_enters() =>
            {
                Ok(())
            }
            Amount::SnowManaSpent => Err(Malformed::NotYet(
                "Amount::SnowManaSpent outside the object's own spell or enters ability",
            )),
            // Such a trigger carries the number too, and the payment asks which spells it is
            // about, of a face, before the spell is on the stack.
            Amount::ManaSpentFrom {
                objects: Objects::TriggeredOn,
                ..
            }
            | Amount::ManaSpentFromType {
                objects: Objects::TriggeredOn,
                ..
            } if matches!(
                self.ability.trigger(),
                Some(Trigger {
                    event: TriggerEvent::Casts,
                    subject: Subject::A(crate::Filter::Any | crate::Filter::Types(_)),
                    whose: Players::You,
                    ..
                })
            ) =>
            {
                Ok(())
            }
            Amount::ManaSpentFrom { .. } => Err(Malformed::NotYet(
                "Amount::ManaSpentFrom outside the object's own spell or enters ability, or a \
                 \"whenever you cast a [card type] spell\" trigger",
            )),
            Amount::ManaSpentFromType { .. } => Err(Malformed::NotYet(
                "Amount::ManaSpentFromType outside the object's own spell or enters ability, or a \
                 \"whenever you cast a [card type] spell\" trigger",
            )),
            Amount::Devoured(_) | Amount::DevouredMatching(..) => {
                Err(Malformed::NotYet("Amount::Devoured of another object"))
            }
            // The damage prevented (see CR 615.5).
            Amount::Carried
                if matches!(
                    self.ability.replacement(),
                    Some(crate::Replacement {
                        replaces: crate::Replaced::None,
                        rewrite: crate::Rewrite::Also,
                    })
                ) =>
            {
                Ok(())
            }
            // How the vote went, which what follows it reads.
            Amount::Votes(option) if (*option as usize) < self.vote_options => Ok(()),
            Amount::Votes(_) => Err(Malformed::NotYet(
                "Amount::Votes of no option of a vote that the instruction is part of",
            )),
            // What `Effect::WithSavedCount` found, which its body reads.
            Amount::Carried if self.in_saved_count => Ok(()),
            Amount::Carried => match self.ability.trigger() {
                // "That much damage" would be the damage to every recipient, creature or not.
                Some(trigger) if trigger.event.damages_one_or_more() => Err(Malformed::Carried),
                // Nor is one of several players' damage "that much".
                Some(trigger) if trigger.is_batched_player_damage() => Err(Malformed::Carried),
                Some(_)
                    if self.ability.counts_entrants()
                        || self.ability.counts_exiled()
                        || self.ability.counts_put_into_graveyard() =>
                {
                    Ok(())
                }
                Some(trigger) if trigger.delayed => Ok(()),
                // The number of cards milled together that the trigger is about.
                Some(trigger) if trigger.batched && trigger.is_of_milled_cards() => Ok(()),
                // The value discovered (see CR 701.57a), and the life paid (see CR 119.4).
                Some(Trigger {
                    event: TriggerEvent::Acts(acts),
                    ..
                }) if acts.within(Acts::of(Act::Discovers).or(Acts::of(Act::PaysLife))) => Ok(()),
                Some(
                    Trigger {
                        event:
                            TriggerEvent::DealsDamage { .. }
                            | TriggerEvent::IsDealtDamage { .. }
                            | TriggerEvent::IsDealtDamageAtLeast(_)
                            | TriggerEvent::GainsLife
                            | TriggerEvent::GainsLifeFromSpell(_)
                            | TriggerEvent::LosesLife
                            | TriggerEvent::DamagePreventedTo(_)
                            // How much mana the permanent produced.
                            | TriggerEvent::ManaAbilityResolves
                            // The number of counters the player got.
                            | TriggerEvent::GetsCounters(_)
                            // The number of counters removed.
                            | TriggerEvent::CountersRemoved(_)
                            // "Whenever you attack with ...", whose amount is the number
                            // of the attackers (CR 508.3d).
                            | TriggerEvent::PlayerAttacks(_)
                            // Total combat damage those creatures dealt to that player or battle
                            // (CR 510.2).
                            | TriggerEvent::CombatDamageBatch
                            | TriggerEvent::CombatDamageBatchOrBattle
                            | TriggerEvent::CombatDamageToPlayersTogether(_),
                        ..
                    }
                    | Trigger {
                        // The excess damage dealt to one permanent (CR 120.10).
                        event:
                            TriggerEvent::DealtExcessNoncombatDamage
                            | TriggerEvent::DealtExcessDamage,
                        batched: false,
                        ..
                    }
                    | Trigger {
                        event:
                            TriggerEvent::Discards
                            | TriggerEvent::DiscardedByOpponent
                            | TriggerEvent::CountersPut(_)
                            | TriggerEvent::CountersPutOnAny(_)
                            | TriggerEvent::CountersPutAnywhere
                            | TriggerEvent::UntapsInUntapStep
                            | TriggerEvent::DiesTotalingPower,
                        batched: true,
                        ..
                    },
                ) => Ok(()),
                Some(Trigger {
                    event: TriggerEvent::Acts(acts),
                    ..
                }) if (acts.has(crate::Act::Scry) || acts.has(crate::Act::ScryBottom))
                    && acts.within(
                        crate::Acts::of(crate::Act::Scry)
                            .or(crate::Acts::of(crate::Act::ScryBottom)),
                    ) =>
                {
                    Ok(())
                }
                _ => Err(Malformed::Carried),
            },
            Amount::ManaSpentOnEntrants => match self.ability.trigger() {
                Some(trigger) if trigger.is_batched_entry() => Ok(()),
                _ => Err(Malformed::NotYet(
                    "Amount::ManaSpentOnEntrants outside a \"one or more ... enter\" trigger",
                )),
            },
            Amount::WereAttached(filter) | Amount::WerePermanents(filter) => {
                match self.ability.trigger() {
                    Some(Trigger {
                        event: TriggerEvent::Dies,
                        alternative: None,
                        batched: false,
                        delayed: false,
                        ..
                    }) => self.attached_equipment(filter),
                    _ => Err(Malformed::NotYet(
                        "Amount::WereAttached or WerePermanents outside a \"dies\" trigger about one permanent",
                    )),
                }
            }
            Amount::TimesResolvedThisTurn
                if self.ability.trigger().is_some()
                    || matches!(self.ability.kind(), crate::AbilityKind::Activated) =>
            {
                Ok(())
            }
            Amount::TimesResolvedThisTurn => Err(Malformed::TriggeredOn),
            // Of the spell whose casting triggered the ability, the source's or another.
            Amount::SpellsCastBefore | Amount::YourInstantsAndSorceriesCastBefore => {
                match self.ability.trigger() {
                    Some(Trigger {
                        event: TriggerEvent::Casts,
                        ..
                    }) => Ok(()),
                    _ => Err(Malformed::CastBefore),
                }
            }
            // How many modes "choose up to X" allows is all that asks it, of the spell cast.
            Amount::ModesChosen => match (self.ability.trigger(), self.ability.modes()) {
                (
                    Some(Trigger {
                        event: TriggerEvent::Casts,
                        ..
                    }),
                    Some(crate::Modal {
                        choose:
                            crate::ModeCount {
                                up_to: Some(Amount::ModesChosen),
                                ..
                            },
                        ..
                    }),
                ) => Ok(()),
                _ => Err(Malformed::NotYet(
                    "Amount::ModesChosen outside the count of modes of a cast trigger",
                )),
            },
            Amount::TriggeringX | Amount::TriggeringTargets => match self.ability.trigger() {
                Some(Trigger {
                    event: TriggerEvent::Casts,
                    alternative: None,
                    ..
                }) if !self.casting() => Ok(()),
                _ => Err(Malformed::NotYet(
                    "Amount::TriggeringX or TriggeringTargets outside an ability that triggers as a spell is cast",
                )),
            },
            Amount::TimesReplicated => match self.ability.trigger() {
                Some(Trigger {
                    event: TriggerEvent::Casts,
                    subject: Subject::This,
                    ..
                }) => Ok(()),
                _ => Err(Malformed::CastBefore),
            },
            // `Those` is by now a card in a graveyard, with no counters and its printed power.
            Amount::Power(Objects::Those)
            | Amount::Toughness(Objects::Those)
            | Amount::Counters(Objects::Those, _)
            | Amount::AllCounters(Objects::Those)
                if matches!(self.those, Those::Sacrificed) =>
            {
                Err(Malformed::ReadsSacrificed)
            }
            Amount::Greatest(stat, _) | Amount::Least(stat, _) if stat.is_of_a_filter_alone() => {
                Err(Malformed::NotYet("the greatest or the least base power"))
            }
            Amount::Count(objects)
            | Amount::Greatest(_, objects)
            | Amount::Least(_, objects)
            | Amount::Distinct(_, objects)
            | Amount::GreatestSharingCreatureType(objects)
            | Amount::AbilitiesAmong(_, objects)
            | Amount::AllCounters(objects)
            | Amount::UnlockedDoors(objects)
            | Amount::DamageTakenThisTurn(objects @ (Objects::This | Objects::Target(_))) => {
                self.objects(objects)
            }
            Amount::DamageTakenFromThisTurn {
                victim: victim @ (Objects::This | Objects::Target(_)),
                by,
            } => both(self.objects(victim), self.players(by)),
            Amount::DividedBy { by: 0, .. } => Err(Malformed::ZeroDivisor),
            Amount::DividedBy { of: amount, .. }
            | Amount::Times(_, amount)
            | Amount::Plus(_, amount)
            | Amount::AtMost(_, amount)
            | Amount::Half { of: amount, .. }
            | Amount::Fraction { of: amount, .. } => self.amount(amount),
            Amount::Difference(from, less)
            | Amount::AbsoluteDifference(from, less)
            | Amount::Sum(from, less) => both(self.amount(from), self.amount(less)),
            Amount::Life(players)
            | Amount::UnspentMana(players)
            | Amount::UnspentManaOf(players, _)
            | Amount::Devotion { players, .. }
            | Amount::PlayerCounters(players, _)
            | Amount::ThoseOf(players)
            | Amount::ShuffledFor(players)
            | Amount::DiscardedThisWayBy(players)
            | Amount::LifePaidThisWayBy(players)
            | Amount::Speed(players)
            | Amount::CompletedDungeonsDistinct(players)
            | Amount::PlayerCount(players)
            | Amount::StartingLife(players)
            | Amount::CommanderCasts(players)
            | Amount::GreatestCommanderManaValue(players)
            | Amount::IdentityColors(players)
            | Amount::DamageDealtByThisToPlayerThisTurn(players)
            | Amount::Party(players) => self.players(players),
            Amount::Tally(_, crate::Tally::NoncombatDamage(crate::ManaColor::Colorless), _) => {
                Err(Malformed::Tally)
            }
            // Damage removes these from a planeswalker or a battle, which no count sees.
            Amount::Tally(
                _,
                crate::Tally::CountersRemoved(
                    crate::CounterKind::Loyalty | crate::CounterKind::Defense,
                ),
                _,
            ) => Err(Malformed::Tally),
            // Each permanent is judged as it enters or is sacrificed, each spell as it becomes cast, and each card
            // as it is put into a graveyard, when nothing resolves and no permanent reads the
            // filter.
            Amount::Tally(
                _,
                crate::Tally::EnteredMatching(filter)
                | crate::Tally::SpellsCastMatching(filter)
                | crate::Tally::GreatestCastManaValue(filter)
                | crate::Tally::SacrificedMatching(filter)
                | crate::Tally::ZoneMoves(crate::ZoneMoves { filter, .. }),
                _,
            ) if filter.needs_a_resolution() || filter.reads_source_power() => {
                Err(Malformed::Tally)
            }
            Amount::Tally(_, crate::Tally::ZoneMoves(moves), _) if !moves.is_kept() => {
                Err(Malformed::Tally)
            }
            // A tally kept as yes or no is a number only inside a comparison with 0 or 1
            // ([`Scope::compared`]).
            Amount::Tally(players, tally, span) if tally.kept_for(*span) && !tally.is_flag() => {
                self.players(players)
            }
            Amount::Tally(..) => Err(Malformed::Tally),
            Amount::Most(players, amount)
            | Amount::Fewest(players, amount)
            | Amount::PlayersWithMore(players, amount) => {
                both(self.players(players), self.amount(amount))
            }
            Amount::PlayersWho(players, condition) => {
                both(self.players(players), self.condition(condition))
            }
            Amount::If {
                condition,
                then,
                otherwise,
            } => both(
                self.condition(condition),
                both(self.amount(then), self.amount(otherwise)),
            ),
            // Read from the last known information once a permanent that is the source has left
            // (see CR 608.2h), as "return it to its owner's hand. If you do, create ... equal to
            // its toughness." Only a permanent keeps it, so an ability of a card elsewhere may
            // not.
            Amount::Power(objects @ Objects::This) | Amount::Toughness(objects @ Objects::This)
                if ZoneSet::BATTLEFIELD.includes(self.ability.zones()) =>
            {
                self.objects(objects)
            }
            // "Destroy that creature. You gain life equal to that creature's toughness."
            Amount::Power(objects @ Objects::TriggeredOn)
            | Amount::Toughness(objects @ Objects::TriggeredOn)
                if departed::keeps_stats(self.ability.trigger()) =>
            {
                self.objects(objects)
            }
            // "Counter that spell. That player creates X tokens, where X is the spell's mana value."
            Amount::ManaValue(objects @ Objects::TriggeredOn)
                if departed::keeps_spell(self.ability.trigger()) =>
            {
                self.objects(objects)
            }
            // A card that leaves exile as its own ability there resolves keeps its counters for the
            // rest of the effect (`vellum_rules`' `Registers::source_counters`).
            Amount::Counters(objects @ Objects::This, _) if self.works_in_exile_alone() => {
                self.objects(objects)
            }
            // A resolution keeps only the numbers of what it sacrificed.
            Amount::ManaSymbols {
                objects: Objects::Sacrificed,
                ..
            } => Err(Malformed::NotYet(
                "Amount::ManaSymbols of Objects::Sacrificed",
            )),
            Amount::ExcessDamage(Objects::TriggeredOn)
                if matches!(
                    self.ability.trigger(),
                    Some(Trigger {
                        event: TriggerEvent::DealsDamage { .. },
                        ..
                    })
                ) =>
            {
                self.objects(&Objects::TriggeredOn)
            }
            Amount::Power(objects)
            | Amount::Toughness(objects)
            | Amount::NotedLifeTotal(objects)
            | Amount::ManaValue(objects)
            | Amount::ColorsOf(objects)
            | Amount::ManaSymbols { objects, .. }
            | Amount::ChosenColorsOf(objects)
            | Amount::ExcessDamage(objects)
            | Amount::Counters(objects, _)
            | Amount::ManaSpent(objects)
            | Amount::ColorsSpentOf(objects) => both(self.kept(objects), self.objects(objects)),
            // Only of permanents that are still on the battlefield: last known information does
            // not keep the toxic abilities that effects gave.
            Amount::TotalToxic(objects @ Objects::Those) if matches!(self.those, Those::Chosen) => {
                both(self.kept(objects), self.objects(objects))
            }
            // Such a trigger carries the card in the graveyard, which has no base power of its own.
            Amount::BasePower(Objects::TriggeredOn)
                if let Some(trigger) = self.ability.trigger()
                    && trigger.event.to_graveyard_from_battlefield() =>
            {
                Err(Malformed::NotYet(
                    "Amount::BasePower of the card that Trigger::PutIntoGraveyard carries",
                ))
            }
            Amount::BasePower(objects @ (Objects::Each | Objects::This | Objects::TriggeredOn))
            | Amount::TimesMutated(objects @ Objects::This)
            | Amount::DamageBySourceThisTurn(objects @ Objects::This)
            | Amount::TotalToxic(objects @ Objects::All { .. }) => self.objects(objects),
            Amount::TotalToxic(_) => Err(Malformed::NotYet(
                "Amount::TotalToxic of anything but a permanent just chosen and Objects::All",
            )),
            Amount::BasePower(_) => Err(Malformed::NotYet(
                "Amount::BasePower of anything but Objects::Each, Objects::This or Objects::TriggeredOn",
            )),
            // Only the source of an ability keeps its last-known information for it, and a target
            // that has left is illegal.
            Amount::DamageTakenThisTurn(_) => Err(Malformed::NotYet(
                "Amount::DamageTakenThisTurn of anything but Objects::This and a target",
            )),
            Amount::DamageTakenFromThisTurn { .. } => Err(Malformed::NotYet(
                "Amount::DamageTakenFromThisTurn of anything but Objects::This and a target",
            )),
            Amount::DamageBySourceThisTurn(_) => Err(Malformed::NotYet(
                "Amount::DamageBySourceThisTurn of anything but Objects::This",
            )),
            // The layers read it of each permanent an ability affects.
            Amount::AttacksThisTurn(Objects::Those) | Amount::BushidoPoints(Objects::Those)
                if matches!(self.ability.kind(), crate::AbilityKind::Static) =>
            {
                Ok(())
            }
            Amount::BushidoPoints(_) => Err(Malformed::NotYet(
                "Amount::BushidoPoints outside what a static ability changes of each permanent",
            )),
            Amount::AttacksThisTurn(_) => Err(Malformed::NotYet(
                "Amount::AttacksThisTurn outside what a static ability changes of each permanent",
            )),
            Amount::CastsOfCommander(objects @ (Objects::This | Objects::TriggeredOn)) => {
                self.objects(objects)
            }
            Amount::CastsOfCommander(_) => Err(Malformed::NotYet(
                "Amount::CastsOfCommander of anything but Objects::This and Objects::TriggeredOn",
            )),
            Amount::TimesMutated(_) => Err(Malformed::NotYet(
                "Amount::TimesMutated of anything but Objects::This",
            )),
            Amount::AsCast(amount) => self.amount_as_cast(amount),
            // `instruction.rs` checks the one place it is legal, as it does the next.
            Amount::OfEach(_) => Err(Malformed::NotYet(
                "Amount::OfEach outside the count of Effect::AddCounters",
            )),
            // `Amount::Divided` is checked by `instruction.rs` in the two places it is legal.
            // `Amount::DividedEvenly` is checked there too.
            Amount::Divided { .. } | Amount::DividedEvenly { .. } => Err(Malformed::Target),
        }
    }

    /// A comparison of two amounts ([`crate::Condition::Compare`]). A tally kept as yes or no
    /// may be compared this turn with 0 or 1 alone ([`crate::Tally::reads_flag`]).
    pub(super) const fn compared(
        self,
        left: &Amount,
        comparison: Comparison,
        right: &Amount,
    ) -> Checked {
        if let (Amount::Tally(players, tally, span), Amount::Fixed(n)) = (left, right)
            && tally.reads_flag(*span, comparison, *n as i64).is_some()
        {
            return self.players(players);
        }
        both(self.amount(left), self.amount(right))
    }
}
