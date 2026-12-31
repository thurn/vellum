//! Copying spells, including how many copies to make and who may choose new targets.

use super::Ctx;
use crate::effect::{Amount, CopyChange, Effect, Objects, PaidAmount, Players};
use crate::index::ExceptIx;
use crate::{Quality, Subject, TriggerEvent};

impl Ctx {
    /// Whether a delayed ability of this face carries the X announced for the spell that makes it:
    /// "When you next cast an instant or sorcery spell this turn, copy that spell X times."
    fn delays_carrying_x(&self) -> bool {
        let carries_x = |effect: &Effect| {
            matches!(
                effect,
                Effect::Delay {
                    carrying: Some(Amount::X),
                    ..
                }
            )
        };
        self.trigger.is_some_and(|trigger| trigger.delayed)
            && self.face.is_some_and(|face| {
                (face.abilities.iter())
                    .flat_map(crate::Ability::data_effects)
                    .any(|effect| effect.any(&carries_x))
            })
    }

    /// How many copies: "", " twice", " 3 times", " X times" or " for each of [amount]".
    fn copy_times(&mut self, count: Amount) -> String {
        match count {
            Amount::Fixed(1) => String::new(),
            Amount::Fixed(2) => " twice".to_owned(),
            Amount::Fixed(n) => format!(" {n} times"),
            Amount::X => " X times".to_owned(),
            Amount::Carried if self.delays_carrying_x() => " X times".to_owned(),
            Amount::YourInstantsAndSorceriesCastBefore => {
                " for each other instant and sorcery spell you've cast before it this turn"
                    .to_owned()
            }
            Amount::CommanderCasts(players) => {
                format!(" for each time {}", self.has_cast_commander(players))
            }
            Amount::Distinct(Quality::CounterKind, objects) => {
                format!(
                    " for each kind of counter among {}",
                    self.counted_objects(*objects)
                )
            }
            other @ (Amount::ThatMany
            | Amount::Paid(
                PaidAmount::CountersPaid
                | PaidAmount::TotalPowerPaid
                | PaidAmount::CrewPaymentCount
                | PaidAmount::LifePaidToActivate(_)
                | PaidAmount::EntryLifePaid(_)
                | PaidAmount::TimesReplicated
                | PaidAmount::SacrificedForSpell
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
                | PaidAmount::UpkeepManaSpent(_)
                | PaidAmount::ManaSpentOnEntrants
                | PaidAmount::ColorSpentOnX(_)
                | PaidAmount::ColorSpent(..)
                | PaidAmount::ManaSpent(_),
            )
            | Amount::KeptOnTop
            | Amount::DistinctDieResults
            | Amount::ChosenBefore
            | Amount::NontokensExiledThisWay
            | Amount::CountersPutThisWay
            | Amount::GreatestMovedManaValue
            | Amount::DestroyedMatching(_)
            | Amount::SacrificedMatching(_)
            | Amount::PowerExiledMatching(_)
            | Amount::Votes(_)
            | Amount::VotesReceived
            | Amount::DestroyedThisWay
            | Amount::ManaValueDestroyed
            | Amount::Carried
            | Amount::ThoseOf(_)
            | Amount::ShuffledFor(_)
            | Amount::DiscardedThisWayBy(_)
            | Amount::LifePaidThisWayBy(_)
            | Amount::ManaPaidThisWayBy(_)
            | Amount::Count(_)
            | Amount::Times(..)
            | Amount::DividedBy { .. }
            | Amount::Half { .. }
            | Amount::Fraction { .. }
            | Amount::Plus(..)
            | Amount::Difference(..)
            | Amount::AbsoluteDifference(..)
            | Amount::Sum(..)
            | Amount::Quotient(..)
            | Amount::Greatest(..)
            | Amount::Least(..)
            | Amount::Distinct(..)
            | Amount::Party(_)
            | Amount::Power(_)
            | Amount::Toughness(_)
            | Amount::Devoured(_)
            | Amount::DevouredMatching(..)
            | Amount::TimesMutated(_)
            | Amount::CastsOfCommander(_)
            | Amount::Divided { .. }
            | Amount::DividedEvenly { .. }
            | Amount::PlayersAttacked
            | Amount::UnspentMana(_)
            | Amount::UnspentManaOf(..)
            | Amount::ExcessDamage(_)
            | Amount::GreatestSharingCreatureType(_)
            | Amount::AbilitiesAmong(..)
            | Amount::UnlockedDoors(_)
            | Amount::MatchingManaValues(_)
            | Amount::AllPlayerCounters(_)
            | Amount::ManaValue(_)
            | Amount::TotalToxic(_)
            | Amount::StickerTotal { .. }
            | Amount::ColorsOf(_)
            | Amount::ChosenColorsOf(_)
            | Amount::CreatureTypesOf(_)
            | Amount::NotedTypes(_)
            | Amount::NameStickers { .. }
            | Amount::TypeWordCount(_)
            | Amount::GenericInCost(_)
            | Amount::AtMost(..)
            | Amount::Counters(..)
            | Amount::AllCounters(_)
            | Amount::BasePower(_)
            | Amount::OfEach(_)
            | Amount::PlayerCounters(..)
            | Amount::Life(_)
            | Amount::Most(..)
            | Amount::Fewest(..)
            | Amount::PlayersWithMore(..)
            | Amount::PlayersWithAtLeastMore(..)
            | Amount::PlayersWho(..)
            | Amount::Devotion { .. }
            | Amount::ManaSymbols { .. }
            | Amount::If { .. }
            | Amount::Speed(_)
            | Amount::CompletedDungeonsDistinct(_)
            | Amount::PlayerCount(_)
            | Amount::PlayersLost
            | Amount::RemovedFromDraft(_)
            | Amount::HighestNotedInDraft(_)
            | Amount::NotedLifeTotal(_)
            | Amount::StartingLife(_)
            | Amount::LifeAsTurnBegan(_)
            | Amount::UntappedLandsAsTurnBegan(_)
            | Amount::LandsPlayedThisTurn(_)
            | Amount::IdentityColors(_)
            | Amount::GreatestCommanderManaValue(_)
            | Amount::Tally(..)
            | Amount::TimesResolvedThisTurn
            | Amount::SpellsCastBefore
            | Amount::InstantsAndSorceriesCastBefore
            | Amount::GreatestDamageThisTurn
            | Amount::ModesChosen
            | Amount::TriggeringX
            | Amount::TriggeringTargets
            | Amount::PermanentAndSpellColorsThisTurn
            | Amount::ChosenNumber
            | Amount::NotedOnSpell(_)
            | Amount::TwoToTheX
            | Amount::DamageTakenThisTurn(_)
            | Amount::TimesRegeneratedThisTurn(_)
            | Amount::DamageTakenFromThisTurn { .. }
            | Amount::DamageTakenThisTurnFrom(..)
            | Amount::DamageBySourceThisTurn(_)
            | Amount::AttacksThisTurn(_)
            | Amount::GreatestExiledThisTurn(_)
            | Amount::LargestStoredResultGroup(_)
            | Amount::DamageDealtByThisToPlayerThisTurn(_)
            | Amount::AsCast(_)
            | Amount::DieResult
            | Amount::WereAttached(_)
            | Amount::AttachedToRecipient(_)
            | Amount::WerePermanents(_)
            | Amount::BushidoPoints(_)) => format!(" for each of {}", self.amount(other)),
        }
    }

    /// "Copy [spells], except that the copy is red. You may choose new targets for the copy."
    pub(in crate::render) fn copy_spell(
        &mut self,
        spells: Objects,
        count: Amount,
        except: Option<ExceptIx>,
        new_targets: bool,
        controller: Players,
    ) -> Vec<String> {
        let times = self.copy_times(count);
        let changes = except
            .and_then(|ix| self.face?.excepts.get(ix.index()))
            .map_or(&[][..], |exception| exception.0);
        // "Copy any number of target ... spells. You may choose new targets for the copies."
        let single = count == Amount::Fixed(1)
            && !(matches!(spells, Objects::Target(_)) && self.is_plural(spells));
        let the_copy = if single { "the copy" } else { "the copies" };
        let gained = self.copy_gained_abilities(changes, single);
        let except = if gained.is_some() {
            String::new()
        } else {
            self.copy_exceptions(changes, single)
        };
        let again = (self.wording).is_some_and(|wording| wording.copies_additional_time());
        let times = if again {
            " an additional time".to_owned()
        } else {
            times
        };
        let rest = format!("{times}{except}");
        // Demonstrate's "That player copies the spell": another player puts the copy on the
        // stack and chooses its targets.
        let itself = spells == Objects::This
            && (self.trigger).is_some_and(|t| {
                t.event == TriggerEvent::Casts && matches!(t.subject, Subject::This)
            });
        // "Whenever you copy a spell, up to one target opponent may also copy that spell. They may
        // choose new targets for that copy."
        let also = (self.trigger).is_some_and(|t| t.event == TriggerEvent::Copies);
        let copy = if itself && controller == Players::You {
            // "When you cast this spell, copy it for each time ...".
            format!("copy it{rest}")
        } else if controller == Players::You {
            self.acts(("copy", "copies"), spells, &rest)
        } else {
            let verbs = if also {
                ("also copy", "also copies")
            } else {
                ("copy", "copies")
            };
            self.clause(controller, verbs, |c| format!("{}{rest}", c.moved(spells)))
        };
        let mut clauses = vec![copy];
        if let Some(gained) = gained {
            clauses.push(gained);
        }
        let inline = self.trigger.is_some_and(|t| t.this_turn) && self.records_and_or_nothing(0);
        // "Copy that spell and you may choose new targets for the copy": the card's text can
        // join the two sentences.
        let joined = new_targets && controller == Players::You && !inline && self.takes_and_join();
        if new_targets && controller == Players::You && (inline || joined) {
            use std::fmt::Write as _;
            let _ = write!(clauses[0], " and you may choose new targets for {the_copy}");
        } else if new_targets && controller == Players::You {
            clauses.push(format!("you may choose new targets for {the_copy}"));
        } else if new_targets {
            let the_copy = if also && single {
                "that copy"
            } else {
                the_copy
            };
            clauses.push(format!("they may choose new targets for {the_copy}"));
        }
        clauses
    }

    /// ", except that the copy is red": what `changes` make different about the copy,
    /// where `single` says there is one copy.
    fn copy_exceptions(&mut self, changes: &[CopyChange], single: bool) -> String {
        // The colors the last change that sets them sets (CR 707.9b).
        let colors = changes.iter().rev().find_map(|change| match *change {
            CopyChange::Colors(colors) => Some(colors.read(&self.words)),
            CopyChange::AddColors(_)
            | CopyChange::KeepColors
            | CopyChange::PowerToughness(..)
            | CopyChange::SourcePowerToughness
            | CopyChange::GroupPowerToughness
            | CopyChange::HalfLastPowerToughnessUp
            | CopyChange::AddSubtype(_)
            | CopyChange::AddCardTypes(_)
            | CopyChange::SetCardTypes(_)
            | CopyChange::Name(_)
            | CopyChange::WithoutSupertypes(_)
            | CopyChange::StartingLoyalty(_)
            | CopyChange::StartingLoyaltyOfSacrificed
            | CopyChange::WithSupertypes(_)
            | CopyChange::CreatureType(_)
            | CopyChange::OnlySubtype(_)
            | CopyChange::Has(_)
            | CopyChange::WithoutSoulbond
            | CopyChange::WithoutManaCost
            | CopyChange::IfCreature { .. }
            | CopyChange::IfNotCreature(_)
            | CopyChange::AddKeywords(_) => None,
        });
        let without = changes
            .iter()
            .fold(crate::Supertypes::NONE, |all, change| match *change {
                CopyChange::WithoutSupertypes(set) => all.union(set),
                CopyChange::WithSupertypes(_)
                | CopyChange::StartingLoyalty(_)
                | CopyChange::StartingLoyaltyOfSacrificed
                | CopyChange::CreatureType(_)
                | CopyChange::OnlySubtype(_)
                | CopyChange::PowerToughness(..)
                | CopyChange::SourcePowerToughness
                | CopyChange::GroupPowerToughness
                | CopyChange::HalfLastPowerToughnessUp
                | CopyChange::Colors(_)
                | CopyChange::AddColors(_)
                | CopyChange::KeepColors
                | CopyChange::AddSubtype(_)
                | CopyChange::AddCardTypes(_)
                | CopyChange::SetCardTypes(_)
                | CopyChange::Name(_)
                | CopyChange::Has(_)
                | CopyChange::WithoutSoulbond
                | CopyChange::WithoutManaCost
                | CopyChange::IfCreature { .. }
                | CopyChange::IfNotCreature(_)
                | CopyChange::AddKeywords(_) => all,
            });
        let the_copy = if single { "the copy" } else { "the copies" };
        // "Except the copy is a 1/1 Spirit in addition to its other types".
        if let [
            CopyChange::PowerToughness(power, toughness),
            CopyChange::AddSubtype(subtype),
        ] = changes
        {
            let verb = if single { "is" } else { "are" };
            let what = super::super::words::with_article(&format!(
                "{power}/{toughness} {}",
                subtype.name()
            ));
            return format!(", except {the_copy} {verb} {what} in addition to its other types");
        }
        let mut except = colors.map_or(String::new(), |colors| {
            let words = super::super::words::colors(colors);
            format!(
                ", except that {the_copy} is {}",
                super::super::words::list(&words, "and")
            )
        });
        if without.contains(crate::Supertypes::LEGENDARY) {
            except.push_str(", except ");
            except.push_str(if single { "it" } else { "they" });
            except.push_str(" isn't legendary if the spell is legendary");
        }
        for &change in changes {
            if matches!(
                change,
                CopyChange::AddKeywords(_)
                    | CopyChange::WithSupertypes(_)
                    | CopyChange::Has(_)
                    | CopyChange::WithoutSoulbond
            ) {
                except.push_str(", except ");
                except.push_str(&self.copy_change(change, !single));
            }
        }
        except
    }

    /// "the copy gains haste and \"At the beginning of the end step, sacrifice this token.\"":
    /// a spell-copy exception whose only changes grant keywords or abilities.
    fn copy_gained_abilities(&mut self, changes: &[CopyChange], single: bool) -> Option<String> {
        if changes.is_empty()
            || !changes
                .iter()
                .all(|change| matches!(change, CopyChange::AddKeywords(_) | CopyChange::Has(_)))
        {
            return None;
        }
        let mut parts = Vec::new();
        for &change in changes {
            match change {
                CopyChange::AddKeywords(keywords) => {
                    parts.extend(super::super::words::keywords(keywords));
                }
                CopyChange::Has(ix) => {
                    let this = std::mem::replace(&mut self.this, "this token".to_owned());
                    let granted = self.granted(ix);
                    self.this = this;
                    parts.push(granted);
                }
                _ => unreachable!("guarded by all() above"),
            }
        }
        let the_copy = if single { "the copy" } else { "the copies" };
        let gains = if single { "gains" } else { "gain" };
        Some(format!(
            "{the_copy} {gains} {}",
            super::super::words::list(&parts, "and")
        ))
    }
}
