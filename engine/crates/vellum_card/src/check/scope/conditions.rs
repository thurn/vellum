//! The checks of one condition, and of the objects and players it asks about.

use crate::PlayerDamage;

use super::super::{Checked, Condition, Filter, Malformed, Objects, Scope, both, trigger};

impl Scope<'_> {
    pub(in crate::check) const fn conditions(self, conditions: &[Condition]) -> Checked {
        let mut i = 0;
        while i < conditions.len() {
            if let Err(malformed) = self.condition(&conditions[i]) {
                return Err(malformed);
            }
            i += 1;
        }
        Ok(())
    }

    #[allow(clippy::too_many_lines, reason = "one arm per condition")]
    pub(in crate::check) const fn condition(self, condition: &Condition) -> Checked {
        if let Err(malformed) = self.status_of_those(condition) {
            return Err(malformed);
        }
        match condition {
            Condition::AbilityNotUsedThisTurn
            | Condition::ActivatedAtLeastThisTurn(_)
            | Condition::CycledThisNameAtLeast(_)
            | Condition::CastAnotherOfThisName
            | Condition::EchoDue
            | Condition::WasBlockingAtDeath
            | Condition::CameUnderControlThisTurn
            | Condition::ControlledSinceYourTurnBegan
            | Condition::HasAnotherActivatedAbility
            | Condition::TributeNotPaid
            | Condition::MeldPair(_)
            | Condition::Paid(_)
            | Condition::SpentMana(_)
            | Condition::ActivationSpentFrom(_)
            | Condition::SpentSnowMana
            | Condition::SpentSnowManaOfSpellsColor
                if self.casting() =>
            {
                Err(Malformed::CastCondition)
            }
            Condition::AbilityNotUsedThisTurn
            | Condition::ActivatedAtLeastThisTurn(_)
            | Condition::CycledThisNameAtLeast(_)
            | Condition::EchoDue
            | Condition::WasBlockingAtDeath
            | Condition::PlayedLandThisTurn
            | Condition::CameUnderControlThisTurn
            | Condition::ControlledSinceYourTurnBegan
            | Condition::HasAnotherActivatedAbility
            | Condition::TributeNotPaid
                if matches!(self.source, super::super::Source::None) =>
            {
                Err(Malformed::NeedsSource)
            }
            Condition::HasGranted { ability, .. } if ability.index() >= self.face.grants.len() => {
                Err(Malformed::Grant)
            }
            Condition::CastAnotherOfThisName
                if !matches!(self.ability.kind(), crate::AbilityKind::Spell) =>
            {
                Err(Malformed::NotYet(
                    "Condition::CastAnotherOfThisName of no spell",
                ))
            }
            Condition::CycledThisNameAtLeast(n) if *n > Condition::CYCLES_COUNTED => {
                Err(Malformed::NotYet(
                    "Condition::CycledThisNameAtLeast of more than Condition::CYCLES_COUNTED",
                ))
            }
            Condition::MostCommonColor(colors) if colors.0.count_ones() != 1 => Err(
                Malformed::NotYet("Condition::MostCommonColor of anything but one color"),
            ),
            Condition::Did
            | Condition::ChosenColorMostCommon
            | Condition::MostCommonColor(_)
            | Condition::DidEach
            | Condition::SharesProducedColor(_)
            | Condition::PowerBecameThisWay(_)
            | Condition::SearchedLibraryThisWay
            | Condition::DamageHistory(PlayerDamage::ByThis)
            | Condition::DealtDamageToPlayer
            | Condition::WonFlip
            | Condition::WonClash
            | Condition::PlacedSticker(_)
            | Condition::RolledAtLeast(_)
            | Condition::SpentMana(_)
            | Condition::ItIs(_)
            | Condition::GuessedInDraft(_)
            | Condition::AbilityNotUsedThisTurn
            | Condition::ActivatedAtLeastThisTurn(_)
            | Condition::CycledThisNameAtLeast(_)
            | Condition::OneSourceDealtAtLeast(_)
            | Condition::CastAnotherOfThisName
            | Condition::EchoDue
            | Condition::WasBlockingAtDeath
            | Condition::StartingDeckAtLeast(_)
            | Condition::PlayedLandThisTurn
            | Condition::CameUnderControlThisTurn
            | Condition::ControlledSinceYourTurnBegan
            | Condition::HasAnotherActivatedAbility
            | Condition::TributeNotPaid
            | Condition::AttackingDesignation(_)
            | Condition::IsExtraTurn
            | Condition::DeclareAttackersWithMultipleDefenders
            | Condition::FirstOfTurn(crate::TurnStep::BeginningOfCombat | crate::TurnStep::End)
            | Condition::During { turn: None, .. }
            | Condition::RolledDoubles => Ok(()),
            Condition::UnattachedFrom(filter)
                if matches!(self.ability.kind(), crate::AbilityKind::Activated) =>
            {
                self.filter(filter)
            }
            Condition::UnattachedFrom(_) => Err(Malformed::NotYet(
                "Condition::UnattachedFrom outside an activated ability",
            )),
            Condition::ActivationSpentFrom(_) | Condition::ReturnedLandHadNonbasicType
                if matches!(self.ability.kind(), crate::AbilityKind::Activated) =>
            {
                Ok(())
            }
            Condition::ReturnedLandHadNonbasicType => Err(Malformed::NotYet(
                "Condition::ReturnedLandHadNonbasicType outside an activated ability",
            )),
            Condition::SpentSnowMana
                if matches!(self.ability.kind(), crate::AbilityKind::Spell)
                    || self.ability.triggers_as_this_enters() =>
            {
                Ok(())
            }
            Condition::SpentSnowMana => Err(Malformed::NotYet(
                "Condition::SpentSnowMana outside the object's own spell or enters ability",
            )),
            // The payment asks which spells the trigger is about, of a face, before the spell is
            // on the stack.
            Condition::SpentSnowManaOfSpellsColor
                if matches!(
                    self.ability.trigger(),
                    Some(crate::Trigger {
                        event: crate::TriggerEvent::Casts,
                        subject: crate::Subject::A(crate::Filter::Any | crate::Filter::Types(_)),
                        whose: crate::Players::You,
                        ..
                    })
                ) =>
            {
                Ok(())
            }
            Condition::SpentSnowManaOfSpellsColor => Err(Malformed::NotYet(
                "Condition::SpentSnowManaOfSpellsColor outside a \"whenever you cast a [card type] \
                 spell\" trigger",
            )),
            Condition::ActivationSpentFrom(_) => Err(Malformed::NotYet(
                "Condition::ActivationSpentFrom outside an activated ability",
            )),
            Condition::FirstOfTurn(_) => Err(Malformed::NotYet(
                "the first of a turn's steps other than a combat phase or an end step",
            )),
            Condition::During {
                turn: Some(players),
                ..
            }
            | Condition::DrewInDrawStep(players)
            | Condition::HadNoCardsInHandAtTurnStart(players)
            | Condition::BeganAsMonarch(players)
            | Condition::BentAll(players)
            | Condition::FaceDownPlay(players)
            | Condition::DealtExcessDamage(players)
            | Condition::BeenAttackedThisStep(players)
            | Condition::AttackedYouLastTurn(players)
            | Condition::AttackedYouThisCombat(players)
            | Condition::HigherLifeThanAnotherOpponent(players)
            | Condition::TurnOf(players)
            | Condition::StartingPlayer(players)
            | Condition::Holds(players, _)
            | Condition::RingTempted { players, .. }
            | Condition::TurnsBegun(players, ..)
            | Condition::BegunExtraTurnThisGame(players)
            | Condition::CompletedDungeon(players)
            | Condition::CompletedDungeonNamed(players, _)
            | Condition::CastSpellOfColor(players, _)
            | Condition::CastSpellThisTurn(players, _)
            | Condition::AttackedWith(players, _)
            | Condition::AttackedWithThisCombat(players, _)
            | Condition::AttackedWithTotalPower(players, _)
            | Condition::AttackedWithThis(players)
            | Condition::DealtCombatDamageBy { players, .. }
            | Condition::DealtCombatDamageWith { players, .. } => self.players(players),
            Condition::IsPlayer(who, among) => both(self.players(who), self.players(among)),
            Condition::AttackedPlayerThisTurn { attacker, defender } => {
                both(self.players(attacker), self.players(defender))
            }
            Condition::AttackedPlayerThisTurnWith {
                attacker,
                filter,
                defender,
            } => both(self.history(attacker, filter), self.players(defender)),
            Condition::EnteredThisTurnUnder {
                players, filter, ..
            }
            | Condition::EnteredLastTurnUnder {
                players, filter, ..
            }
            | Condition::AttackedWithAtLeast(players, filter, _)
            | Condition::PutCounterOnThisTurn(players, filter)
            | Condition::SacrificedThisTurn(players, filter) => self.history(players, filter),
            // Asked of the ability's source, and noted with no source for the filter to name.
            Condition::CrewedThisTurnBy(filter) => both(
                self.objects(&Objects::This),
                self.history(&crate::Players::You, filter),
            ),
            Condition::DealtCombatDamageWithTypeOfThis => self.objects(&Objects::This),
            Condition::DealtCombatDamageByThis(players) => self.dealt_by_this(players),
            Condition::FirstCastThisTurn { filters, .. } => self.first_cast(filters),
            Condition::CastAnother(filter) => self.cast_another(filter),
            Condition::AsCast(condition) => self.as_cast(condition),
            // The evoke cost that the face gives the spell of the permanent it grants evoke to.
            Condition::Paid(crate::CastingKind::Evoke)
                if self.granted
                    && self.ability.is_evoke()
                    && super::super::given_evoke::gives(self.face) =>
            {
                Ok(())
            }
            // The offspring cost that the face gives the spell of the permanent it grants
            // offspring to.
            Condition::Paid(crate::CastingKind::Offspring)
                if self.granted
                    && self.ability.is_offspring()
                    && super::super::given_evoke::gives_offspring(self.face) =>
            {
                Ok(())
            }
            Condition::Paid(kind) => self.paid(*kind),
            Condition::CardsAboveInGraveyard(objects, filter, _)
            | Condition::CardDirectlyAboveInGraveyard(objects, filter) => {
                both(self.objects(objects), self.filter(filter))
            }
            Condition::Compare(left, comparison, right) => self.compared(left, *comparison, right),
            Condition::Is(Objects::Paid(_) | Objects::DestroyedBySpell, filter) => {
                super::super::costs::paid_kind(filter)
            }
            // "If that spell targets only this creature", of the spell a cast trigger is about.
            Condition::Is(Objects::TriggeredOn, Filter::Targets { what, .. }) => {
                self.cast_spell_targets(what)
            }
            // "If it's controlled by the chosen player and if it targets you", of a target spell or
            // ability.
            Condition::Is(objects @ Objects::Target(_), filter) if filter.reads_spell_targets() => {
                both(self.objects(objects), self.entry_on_stack(filter))
            }
            // Kept of a moved target too: see `Known` in `vellum_rules`.
            Condition::Is(objects, Filter::DealtDamageThisTurn | Filter::Attacking) => {
                self.objects(objects)
            }
            // Asked again once this has left, of the player its trigger recorded.
            Condition::Is(
                Objects::This,
                filter @ Filter::AttackingPlayer(crate::Players::MostLife),
            ) if matches!(self.ability.trigger(), Some(trigger)
                if trigger.records_defending_player()) =>
            {
                self.set_filter(filter)
            }
            Condition::Is(objects, filter) | Condition::CardIs(objects, filter) => both(
                self.unmoved(objects),
                both(self.objects(objects), self.filter(filter)),
            ),
            // Whether what the ability triggered on was a token is read from its last-known
            // information once it has left, so an earlier move changes nothing.
            Condition::Token(objects @ Objects::TriggeredOn) => self.objects(objects),
            Condition::EnteredThisTurn(objects)
            | Condition::WasCastWith(objects, _)
            | Condition::OnBattlefield(objects)
            | Condition::StartedTurnUntapped(objects)
            | Condition::Token(objects)
            | Condition::Cast(objects)
            | Condition::CastFrom(objects, _)
            | Condition::YouDiscarded(objects)
            | Condition::Monstrous(objects)
            | Condition::HasGranted {
                object: objects, ..
            }
            | Condition::AttackingBattle(objects)
            | Condition::AttackingAlone(objects)
            | Condition::AttackedOrBlockedThisCombat(objects)
            | Condition::HadToAttackThisCombat(objects)
            | Condition::AttackedAlongside(objects, _)
            | Condition::AttackedBattleThisTurn(objects)
            | Condition::DealtCombatDamageToCreatureThisTurn(objects)
            | Condition::DamagedAnotherCreatureThisTurn(objects)
            | Condition::FoughtThisTurn(objects)
            | Condition::ReceivedExcessThisTurn(objects)
            | Condition::ColoredManaSymbolsAtLeast(objects, _)
            | Condition::HasSingleTarget(objects)
            | Condition::TargetsControlledCommander(objects)
            | Condition::ControlsNoneOf(objects)
            | Condition::Paired(objects)
            | Condition::PairedWithSoulbond(objects)
            | Condition::Renowned(objects) => both(self.unmoved(objects), self.objects(objects)),
            Condition::EnteredOrCastFromYour(_) | Condition::EnteredUncast => both(
                trigger::entered_or_cast(self.ability),
                self.objects(&Objects::TriggeredOn),
            ),
            Condition::FoughtAlone(objects) => both(
                trigger::fought_alone(self.ability, objects),
                self.objects(objects),
            ),
            Condition::Sacrificed(objects) => both(
                trigger::sacrificed(self.ability, objects),
                self.objects(objects),
            ),
            Condition::AttackingThatPlayerAlone(objects) => both(
                self.players(&crate::Players::DefendingPlayer),
                both(self.unmoved(objects), self.objects(objects)),
            ),
            Condition::DefenderAtMaxOpponentLife => self.players(&crate::Players::DefendingPlayer),
            Condition::ChoseOtherRingBearer => trigger::chose_other_ring_bearer(self.ability),
            Condition::ActivationCostHasX => trigger::activation_cost_has_x(self.ability),
            Condition::ActivationCostHasTap => trigger::activation_cost_has_tap(self.ability),
            Condition::AnotherPlayerSpentManaToCast => trigger::assisted_cast(self.ability),
            Condition::RemovedLoyaltyAtLeast(_) => super::super::loyalty::removed(self.ability),
            Condition::ExploitedByThis => trigger::exploited_by_this(self.ability),
            Condition::EnteredWithThisAbility => trigger::entered_with_this_ability(self.ability),
            Condition::FirstCountersThisTurn(o) => {
                both(trigger::first_counters(self.ability, o), self.objects(o))
            }
            Condition::FirstTimeTappedThisTurn(o) => both(
                super::super::this_turn::first_tap(self.ability, o),
                self.objects(o),
            ),
            Condition::FirstCountersOfKindThisTurn(o, kind) => both(
                trigger::first_counters_of_kind(self.ability, o, *kind),
                self.objects(o),
            ),
            Condition::ReceivedCounterThisTurn(o) => self.received_counter(o),
            Condition::PutCounterThisTurn(who, what, kind) => self.put_counter(who, what, *kind),
            Condition::DamageHistory(PlayerDamage::BySpellThisTurn(spells)) => self.filter(spells),
            Condition::DamageHistory(PlayerDamage::ControlledLastSpell(_)) => {
                Err(Malformed::NotYet(
                    "the controller of the last spell that dealt damage outside Players::Who",
                ))
            }
            Condition::WouldDestroy { spell, objects } => {
                super::super::both(self.objects(spell), self.objects(objects))
            }
            Condition::PlayerCastSameNameThisTurn(players, objects) => {
                super::super::both(self.players(players), self.objects(objects))
            }
            // A moved object is read where it went (CR 701.17c) or as it last was (CR 608.2h).
            Condition::StrictlyGreatestPower(o)
            | Condition::HasChosenName(o)
            | Condition::WasControlledBy(o, _)
            | Condition::AnyWasControlledBy(o, _)
            | Condition::ShareCardType(o)
            | Condition::AllShareCardType(o)
            | Condition::ShareColor(o)
            | Condition::SameColors(o) => self.objects(o),
            Condition::ShareNameAtLeast { among, .. } => self.objects(among),
            Condition::MeldPair(partner) => self.filter(partner),
            Condition::ExiledMatching(filter) => super::super::costs::paid_kind(filter),
            Condition::Not(condition) => self.condition(condition),
            Condition::All(conditions) | Condition::Any(conditions) => self.conditions(conditions),
        }
    }
}
