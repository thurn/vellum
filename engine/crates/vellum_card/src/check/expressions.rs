//! Validate amount expressions against the ability that uses them.

use crate::effect::{Amount, Comparison, Objects, PaidAmount, Players};
use crate::ids::ZoneSet;
use crate::trigger::{Act, Acts, ManaEvent, Subject, Trigger, TriggerEvent};

use super::{Checked, Malformed, Scope, Those, both, departed};

impl Scope<'_> {
    pub(super) const fn amount(self, amount: &Amount) -> Checked {
        match amount {
            // [CR 608.2c]: instructions are followed in the order written, so before the first
            // there is no "that many" to read. What the event counted is `Amount::Carried`.
            //
            // [CR 608.2c]: https://yawgatog.com/resources/magic-rules/#R6082c
            Amount::ThatMany if self.nothing_ran => Err(Malformed::UncountedThatMany),
            Amount::Devoured(_)
            | Amount::DevouredMatching(..)
            | Amount::TimesMutated(_)
            | Amount::CastsOfCommander(_)
            | Amount::Paid(PaidAmount::SacrificedForSpell
            | PaidAmount::EmergeToughness
            | PaidAmount::TimesPaid(_)
            | PaidAmount::TimesKicked
            | PaidAmount::TimesKickedOf(_)
            | PaidAmount::CrewersThisTurn
            | PaidAmount::ColorsSpent
            | PaidAmount::ColorsSpentOf(_)
            | PaidAmount::ActivationColorsSpent
            | PaidAmount::ActivationManaFrom(_)
            | PaidAmount::ManaSpentFrom { .. }
            | PaidAmount::ManaSpentFromType { .. }
            | PaidAmount::SnowManaSpent
            | PaidAmount::UpkeepManaSpent(_))
            | Amount::NotedOnSpell(_)
            | Amount::DamageTakenThisTurn(_)
            | Amount::TimesRegeneratedThisTurn(_)
            | Amount::DamageTakenFromThisTurn { .. }
            | Amount::DamageBySourceThisTurn(_)
            | Amount::AttacksThisTurn(_)
            | Amount::GreatestExiledThisTurn(_)
            | Amount::LargestStoredResultGroup(_)
            | Amount::DamageDealtByThisToPlayerThisTurn(_)
            | Amount::AsCast(_)
            | Amount::X
            | Amount::TwoToTheX
            | Amount::ChosenNumber
                if self.casting() =>
            {
                Err(Malformed::CastCondition)
            }
            // What was spent of one color is remembered by the spell and the permanent it
            // becomes, and read of no other object.
            Amount::Paid(PaidAmount::ColorSpent(Objects::This, _))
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
            // Only a payment for a spell's own {X} is counted, for the spell as it resolves.
            Amount::Paid(PaidAmount::ColorSpentOnX(_))
                if !self.casting() && matches!(self.ability.kind(), crate::AbilityKind::Spell) =>
            {
                Ok(())
            }
            Amount::Paid(PaidAmount::ColorSpentOnX(_)) => Err(Malformed::NotYet(
                "Amount::Paid(PaidAmount::ColorSpentOnX) outside a spell's own ability",
            )),
            Amount::Paid(PaidAmount::ColorSpent(..)) => Err(Malformed::NotYet(
                "Amount::Paid(PaidAmount::ColorSpent) outside the object's own entering",
            )),
            Amount::Paid(PaidAmount::UpkeepManaSpent(_))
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
            Amount::Paid(PaidAmount::UpkeepManaSpent(_)) => Err(Malformed::NotYet(
                "Amount::Paid(PaidAmount::UpkeepManaSpent) outside a cumulative upkeep paid trigger",
            )),
            Amount::DestroyedMatching(filter)
            | Amount::SacrificedMatching(filter)
            | Amount::PowerExiledMatching(filter) => self.left_kind(filter),
            // Only a permanent's own memo says what it devoured.
            Amount::Fixed(_)
            | Amount::Paid(PaidAmount::LifePaidToActivate(Objects::TriggeredOn)
            | PaidAmount::CrewersThisTurn
            | PaidAmount::CountersPaid
            | PaidAmount::TotalPowerPaid
            | PaidAmount::ColorsSpent)
            | Amount::PermanentAndSpellColorsThisTurn
            | Amount::TimesRegeneratedThisTurn(Objects::This)
            | Amount::X
            | Amount::TwoToTheX
            | Amount::ChosenNumber
            | Amount::ThatMany
            | Amount::KeptOnTop
            | Amount::DistinctDieResults
            | Amount::ChosenBefore
            | Amount::NontokensExiledThisWay
            | Amount::CountersPutThisWay
            | Amount::DestroyedThisWay
            | Amount::ManaValueDestroyed
            | Amount::Devoured(Objects::This)
            | Amount::DevouredMatching(Objects::This, _)
            | Amount::CreatureTypesOf(Objects::Those)
            | Amount::NotedTypes(Objects::Target(_))
            | Amount::GreatestDamageThisTurn
            | Amount::PlayersLost | Amount::RemovedFromDraft(_) | Amount::HighestNotedInDraft(_) => Ok(()),
            Amount::Paid(PaidAmount::ActivationColorsSpent | PaidAmount::ActivationManaFrom(_))
                if matches!(self.ability.kind(), crate::AbilityKind::Activated) =>
            {
                Ok(())
            }
            Amount::Paid(PaidAmount::ActivationColorsSpent | PaidAmount::ActivationManaFrom(_)) => {
                Err(Malformed::NotYet(
                    "Amount::Paid(PaidAmount::ActivationColorsSpent) or Amount::Paid(PaidAmount::ActivationManaFrom) outside an activated ability",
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
            Amount::Paid(PaidAmount::CrewPaymentCount) if self.ability.is_on_becoming_crewed() => Ok(()),
            Amount::Paid(PaidAmount::CrewPaymentCount) => Err(Malformed::NotYet(
                "Amount::Paid(PaidAmount::CrewPaymentCount) outside a trigger on this becoming crewed",
            )),
            // Read of the spell itself as it resolves, for one of the costs its face lists.
            Amount::Paid(PaidAmount::TimesPaid(index))
                if matches!(self.ability.kind(), crate::AbilityKind::Spell)
                    && *index < self.face.repeated_costs() =>
            {
                Ok(())
            }
            // "For each time it was kicked" counts the payments of the face's kicker or
            // multikicker costs, and squad's trigger those of its squad cost.
            Amount::Paid(PaidAmount::TimesKicked) if self.face.counts_kicks() => Ok(()),
            Amount::Paid(PaidAmount::TimesPaid(_) | PaidAmount::TimesKicked) => Err(Malformed::Paid),
            Amount::Paid(PaidAmount::SacrificedForSpell) | Amount::NotedOnSpell(_) => Err(Malformed::NotYet(
                "Amount::Paid(PaidAmount::SacrificedForSpell) or Amount::NotedOnSpell outside the counters a permanent enters with",
            )),
            // "The sacrificed creature's toughness" is what the permanent remembers of its emerge
            // spell, and its own enters ability keeps it as it triggers.
            Amount::Paid(PaidAmount::EmergeToughness)
                if matches!(
                    self.ability.trigger(),
                    Some(Trigger {
                        event: TriggerEvent::Enters,
                        subject: Subject::This,
                        ..
                    })
                ) =>
            {
                Ok(())
            }
            Amount::Paid(PaidAmount::EmergeToughness) => Err(Malformed::NotYet(
                "Amount::Paid(PaidAmount::EmergeToughness) outside its permanent's enters ability",
            )),
            // "The number of times that spell was kicked" is read of the spell on the stack, or
            // from the row kept as it left.
            Amount::Paid(PaidAmount::TimesKickedOf(Objects::TriggeredOn))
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
            Amount::Paid(PaidAmount::TimesKickedOf(_)) => Err(Malformed::NotYet(
                "Amount::Paid(PaidAmount::TimesKickedOf) of anything but the spell a cast trigger is about",
            )),
            // The notes of a permanent that has left are kept only for its own abilities.
            Amount::NotedTypes(_) => Err(Malformed::NotYet(
                "Amount::NotedTypes of anything but a target",
            )),
            // Of an object that may have left its zone, nothing keeps the creature types yet.
            Amount::CreatureTypesOf(_) => Err(Malformed::NotYet(
                "Amount::CreatureTypesOf of anything but the permanents a static ability affects",
            )),
            // What was spent is remembered by the spell and the permanent it becomes, and an
            // ability that triggers as that enters carries the number on the stack.
            Amount::Paid(PaidAmount::ManaSpentFrom {
                objects: Objects::This,
                ..
            }
            | PaidAmount::ManaSpentFromType {
                objects: Objects::This,
                ..
            }
            | PaidAmount::SnowManaSpent)
                if matches!(self.ability.kind(), crate::AbilityKind::Spell)
                    || self.ability.triggers_as_this_enters() =>
            {
                Ok(())
            }
            Amount::Paid(PaidAmount::SnowManaSpent) => Err(Malformed::NotYet(
                "Amount::Paid(PaidAmount::SnowManaSpent) outside the object's own spell or enters ability",
            )),
            // Such a trigger carries the number too, and the payment asks which spells it is
            // about, of a face, before the spell is on the stack.
            Amount::Paid(PaidAmount::ManaSpentFrom {
                objects: Objects::TriggeredOn,
                ..
            }
            | PaidAmount::ManaSpentFromType {
                objects: Objects::TriggeredOn,
                ..
            }) if matches!(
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
            Amount::Paid(PaidAmount::ManaSpentFrom { .. }) => Err(Malformed::NotYet(
                "Amount::Paid(PaidAmount::ManaSpentFrom) outside the object's own spell or enters ability, or a \
                 \"whenever you cast a [card type] spell\" trigger",
            )),
            Amount::Paid(PaidAmount::ManaSpentFromType { .. }) => Err(Malformed::NotYet(
                "Amount::Paid(PaidAmount::ManaSpentFromType) outside the object's own spell or enters ability, or a \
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
            Amount::AttachedToRecipient(_) if self.for_a_recipient => Ok(()),
            Amount::AttachedToRecipient(_) => Err(Malformed::NotYet(
                "Amount::AttachedToRecipient outside DamageInstruction::DealDamageToEach",
            )),
            // How the vote went, which what follows it reads.
            Amount::Votes(option) if (*option as usize) < self.vote_options => Ok(()),
            Amount::Votes(_) => Err(Malformed::NotYet(
                "Amount::Votes of no option of a vote that the instruction is part of",
            )),
            Amount::VotesReceived
                if match self.voted_for {
                    crate::effect::VotedFor::Players => self.for_a_player,
                    crate::effect::VotedFor::Creatures => self.for_an_object,
                    crate::effect::VotedFor::Nothing => false,
                } =>
            {
                Ok(())
            }
            Amount::VotesReceived => Err(Malformed::NotYet(
                "Amount::VotesReceived of no one player or creature that a vote was for",
            )),
            // What `Effect::WithSavedCount` found, which its body reads.
            Amount::GreatestMovedManaValue => match self.ability.trigger() {
                Some(trigger) if trigger.is_batched_graveyard_departure() => Ok(()),
                _ => Err(Malformed::Carried),
            },
            Amount::DieResult if self.moved.has_rolled() => Ok(()),
            Amount::DieResult => match self.ability.trigger() {
                Some(trigger) if trigger.event.binds_die_result() && !self.casting() => Ok(()),
                _ => Err(Malformed::NotYet(
                    "Amount::DieResult with no one die rolled or triggered on",
                )),
            },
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
                // "That many" of the targets that the spell was cast with.
                Some(trigger) if trigger.counted_targets().is_some() && !self.casting() => Ok(()),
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
                            | TriggerEvent::Mana(ManaEvent::AbilityResolves)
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
                            | TriggerEvent::DealtExcessDamage
                            // The result of the whole roll (CR 706.2).
                            | TriggerEvent::DiceKept
                            // The result of the roll to visit (CR 701.52a).
                            | TriggerEvent::VisitRoll
                            | TriggerEvent::Visited,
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
            Amount::Paid(PaidAmount::ManaSpentOnEntrants) => match self.ability.trigger() {
                Some(trigger) if trigger.is_batched_entry() => Ok(()),
                _ => Err(Malformed::NotYet(
                    "Amount::Paid(PaidAmount::ManaSpentOnEntrants) outside a \"one or more ... enter\" trigger",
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
            Amount::SpellsCastBefore
            | Amount::YourInstantsAndSorceriesCastBefore
            | Amount::InstantsAndSorceriesCastBefore => match self.ability.trigger() {
                Some(Trigger {
                    event: TriggerEvent::Casts,
                    ..
                }) => Ok(()),
                _ => Err(Malformed::CastBefore),
            },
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
            Amount::Paid(PaidAmount::TimesReplicated) => match self.ability.trigger() {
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
            | Amount::MatchingManaValues(objects)
            | Amount::UnlockedDoors(objects)
            | Amount::DamageTakenThisTurn(objects @ (Objects::This | Objects::Target(_))) => {
                self.objects(objects)
            }
            Amount::DamageTakenFromThisTurn {
                victim: victim @ (Objects::This | Objects::Target(_)),
                by,
            } => both(self.objects(victim), self.players(by)),
            Amount::DamageTakenThisTurnFrom(
                victim @ (Objects::This | Objects::Target(_)),
                sources,
            ) => both(self.objects(victim), self.filter(sources)),
            Amount::DividedBy { by: 0, .. } => Err(Malformed::ZeroDivisor),
            Amount::DividedBy { of: amount, .. }
            | Amount::Times(_, amount)
            | Amount::Plus(_, amount)
            | Amount::AtMost(_, amount)
            | Amount::Half { of: amount, .. }
            | Amount::Fraction { of: amount, .. } => self.amount(amount),
            Amount::Difference(from, less)
            | Amount::AbsoluteDifference(from, less)
            | Amount::Sum(from, less)
            | Amount::Quotient(from, less) => both(self.amount(from), self.amount(less)),
            Amount::Life(players)
            | Amount::UnspentMana(players)
            | Amount::UnspentManaOf(players, _)
            | Amount::Devotion { players, .. }
            | Amount::PlayerCounters(players, _)
            | Amount::ThoseOf(players)
            | Amount::ShuffledFor(players)
            | Amount::DiscardedThisWayBy(players)
            | Amount::LifePaidThisWayBy(players)
            | Amount::ManaPaidThisWayBy(players)
            | Amount::Speed(players)
            | Amount::CompletedDungeonsDistinct(players)
            | Amount::AllPlayerCounters(players)
            | Amount::PlayerCount(players)
            | Amount::StartingLife(players)
            | Amount::LifeAsTurnBegan(players)
            | Amount::UntappedLandsAsTurnBegan(players)
            | Amount::LandsPlayedThisTurn(players)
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
            // Each permanent is judged as it enters, is created or is sacrificed, each spell as it becomes cast, and each card
            // as it is put into a graveyard, when nothing resolves and no permanent reads the
            // filter.
            Amount::Tally(
                _,
                crate::Tally::EnteredMatching(filter)
                | crate::Tally::CreatedMatching(filter)
                | crate::Tally::SpellsCastMatching(filter)
                | crate::Tally::DamageTakenFrom(filter)
                | crate::Tally::GreatestCastManaValue(filter)
                | crate::Tally::SacrificedMatching(filter)
                | crate::Tally::PowerDied(filter)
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
            | Amount::PlayersWithMore(players, amount)
            | Amount::PlayersWithAtLeastMore(players, _, amount) => {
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
                both(
                    self.while_host_attacks(condition).amount(then),
                    self.amount(otherwise),
                ),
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
            // An ability whose source has left keeps the life in the place of its X.
            Amount::Paid(PaidAmount::EntryLifePaid(Objects::This))
                if !self.announces_x() && !self.ability.counts_its_payment() =>
            {
                self.objects(&Objects::This)
            }
            Amount::Paid(PaidAmount::LifePaidToActivate(_)) => Err(Malformed::NotYet(
                "Amount::Paid(PaidAmount::LifePaidToActivate) of anything but Objects::TriggeredOn",
            )),
            Amount::Paid(PaidAmount::EntryLifePaid(_)) => Err(Malformed::NotYet(
                "Amount::Paid(PaidAmount::EntryLifePaid) of anything but Objects::This, or beside an X or a payment",
            )),
            // The source's counters are read as it last existed once an instruction has
            // destroyed it (see CR 608.2h).
            Amount::Counters(objects @ Objects::This, _)
            | Amount::BasePower(objects @ (Objects::Each | Objects::This | Objects::TriggeredOn))
            | Amount::TimesMutated(objects @ Objects::This)
            | Amount::DamageBySourceThisTurn(objects @ Objects::This)
            | Amount::TotalToxic(objects @ Objects::All { .. })
            // A target that has left is illegal, so its type line is always there to read.
            | Amount::TypeWordCount(objects @ (Objects::Target(_) | Objects::This))
            | Amount::GenericInCost(objects @ Objects::TriggeredOn) => self.objects(objects),
            Amount::Power(objects)
            | Amount::Toughness(objects)
            | Amount::NotedLifeTotal(objects)
            | Amount::ManaValue(objects)
            | Amount::ColorsOf(objects)
            | Amount::ManaSymbols { objects, .. }
            | Amount::ChosenColorsOf(objects)
            | Amount::ExcessDamage(objects)
            | Amount::Counters(objects, _)
            | Amount::Paid(PaidAmount::ManaSpent(objects)
            | PaidAmount::ColorsSpentOf(objects)) => both(self.kept(objects), self.objects(objects)),
            // Only of permanents that are still on the battlefield: last known information does
            // not keep the toxic abilities that effects gave.
            Amount::TotalToxic(objects @ Objects::Those) if matches!(self.those, Those::Chosen) => {
                both(self.kept(objects), self.objects(objects))
            }
            Amount::NameStickers { on: None, .. } if self.nothing_ran => {
                Err(Malformed::UncountedThatMany)
            }
            Amount::NameStickers { on: None, .. } => Ok(()),
            // The stickers on a source that has left are on another object (see CR 123.5).
            Amount::NameStickers {
                on: Some(objects @ (Objects::This | Objects::Target(_))),
                ..
            } => self.objects(objects),
            Amount::NameStickers { .. } => Err(Malformed::NotYet(
                "Amount::NameStickers of anything but this object, a target and a placement",
            )),
            Amount::TypeWordCount(_) => Err(Malformed::NotYet(
                "Amount::TypeWordCount of anything but a target and Objects::This",
            )),
            Amount::GenericInCost(_) => Err(Malformed::NotYet(
                "Amount::GenericInCost of anything but Objects::TriggeredOn",
            )),
            Amount::StickerTotal {
                on: on @ Objects::All { .. },
                ..
            } => self.objects(on),
            Amount::StickerTotal { .. } => Err(Malformed::NotYet(
                "Amount::StickerTotal of anything but Objects::All",
            )),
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
            Amount::TimesRegeneratedThisTurn(_) => Err(Malformed::NotYet(
                "Amount::TimesRegeneratedThisTurn of anything but Objects::This",
            )),
            Amount::DamageTakenFromThisTurn { .. } => Err(Malformed::NotYet(
                "Amount::DamageTakenFromThisTurn of anything but Objects::This and a target",
            )),
            Amount::DamageTakenThisTurnFrom(..) => Err(Malformed::NotYet(
                "Amount::DamageTakenThisTurnFrom of anything but Objects::This and a target",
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
            Amount::GreatestExiledThisTurn(objects @ Objects::This)
            | Amount::LargestStoredResultGroup(objects @ Objects::This)
                if matches!(self.ability.kind(), crate::AbilityKind::Static) =>
            {
                self.objects(objects)
            }
            Amount::GreatestExiledThisTurn(_) => Err(Malformed::NotYet(
                "Amount::GreatestExiledThisTurn outside what a static ability says of its own permanent",
            )),
            Amount::LargestStoredResultGroup(_) => Err(Malformed::NotYet(
                "Amount::LargestStoredResultGroup outside what a static ability says of its own permanent",
            )),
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
