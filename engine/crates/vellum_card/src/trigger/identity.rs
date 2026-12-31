//! When two trigger events are the same entry: equality and hashing of [`TriggerEvent`].

use super::TriggerEvent;

impl PartialEq for TriggerEvent {
    #[inline]
    #[allow(
        clippy::too_many_lines,
        reason = "one exhaustive match, a line per event"
    )]
    fn eq(&self, other: &TriggerEvent) -> bool {
        match self {
            TriggerEvent::Chapter { first, last } => {
                matches!(other, TriggerEvent::Chapter { first: a, last: b } if first == a && last == b)
            }
            TriggerEvent::DealsDamage {
                dealing,
                to,
                at_least,
                exactly_toughness,
            } => matches!(
                other,
                TriggerEvent::DealsDamage { dealing: d, to: t, at_least: n, exactly_toughness: e }
                    if dealing == d && to == t && at_least == n && exactly_toughness == e
            ),
            TriggerEvent::Draws(a) => matches!(other, TriggerEvent::Draws(b) if a == b),
            TriggerEvent::SacrificedWhileCasting(a) => {
                matches!(other, TriggerEvent::SacrificedWhileCasting(b) if a == b)
            }
            TriggerEvent::RolledNatural(a) => {
                matches!(other, TriggerEvent::RolledNatural(b) if a == b)
            }
            TriggerEvent::RolledAtLeast(a) => {
                matches!(other, TriggerEvent::RolledAtLeast(b) if a == b)
            }
            TriggerEvent::RolledValue(a) => matches!(other, TriggerEvent::RolledValue(b) if a == b),
            TriggerEvent::RolledNthDie(a) => {
                matches!(other, TriggerEvent::RolledNthDie(b) if a == b)
            }
            TriggerEvent::RolledDieInRange { min, max } => matches!(
                other,
                TriggerEvent::RolledDieInRange { min: a, max: b } if min == a && max == b
            ),
            TriggerEvent::EntersFrom(a) => matches!(other, TriggerEvent::EntersFrom(b) if a == b),
            TriggerEvent::EntersFromOrCastFrom(a) => {
                matches!(other, TriggerEvent::EntersFromOrCastFrom(b) if a == b)
            }
            TriggerEvent::CastsFrom(a) => matches!(other, TriggerEvent::CastsFrom(b) if a == b),
            TriggerEvent::PlaysFrom { from, kind } => matches!(
                other,
                TriggerEvent::PlaysFrom { from: a, kind: b } if from == a && kind == b
            ),
            TriggerEvent::FirstStep(a) => matches!(other, TriggerEvent::FirstStep(b) if a == b),
            TriggerEvent::ClassLevel(a) => matches!(other, TriggerEvent::ClassLevel(b) if a == b),
            TriggerEvent::Step(a) => matches!(other, TriggerEvent::Step(b) if a == b),
            TriggerEvent::AbilityTriggers { cause } => {
                matches!(other, TriggerEvent::AbilityTriggers { cause: other } if cause == other)
            }
            TriggerEvent::PlayerAttacks(a) => {
                matches!(other, TriggerEvent::PlayerAttacks(b) if a == b)
            }
            TriggerEvent::AttacksWith(a) => matches!(other, TriggerEvent::AttacksWith(b) if a == b),
            TriggerEvent::ExploitsMatching(a) => {
                matches!(other, TriggerEvent::ExploitsMatching(b) if a == b)
            }
            TriggerEvent::BecomesTargetOfSpellOf(a) => {
                matches!(other, TriggerEvent::BecomesTargetOfSpellOf(b) if a == b)
            }
            TriggerEvent::BecomesTargetOfSpellPermanentOf(a) => {
                matches!(other, TriggerEvent::BecomesTargetOfSpellPermanentOf(b) if a == b)
            }
            TriggerEvent::GainsLifeFromSpell(a) => {
                matches!(other, TriggerEvent::GainsLifeFromSpell(b) if a == b)
            }
            TriggerEvent::BecomesTargetOfAbilityOf(a) => {
                matches!(other, TriggerEvent::BecomesTargetOfAbilityOf(b) if a == b)
            }
            TriggerEvent::AttacksWithOther(a) => {
                matches!(other, TriggerEvent::AttacksWithOther(b) if a == b)
            }
            TriggerEvent::AttacksWithAtLeast(n, a) => {
                matches!(other, TriggerEvent::AttacksWithAtLeast(m, b) if n == m && a == b)
            }
            TriggerEvent::ControlChanges { from: a } => {
                matches!(other, TriggerEvent::ControlChanges { from: b } if a == b)
            }
            TriggerEvent::DamagePreventedTo(a) => {
                matches!(other, TriggerEvent::DamagePreventedTo(b) if a == b)
            }
            TriggerEvent::BecomesAttached {
                to,
                no_greater_mana_value,
            } => matches!(
                other,
                TriggerEvent::BecomesAttached { to: t, no_greater_mana_value: n }
                    if to == t && no_greater_mana_value == n
            ),
            TriggerEvent::EntersAttached(a) => {
                matches!(other, TriggerEvent::EntersAttached(b) if a == b)
            }
            TriggerEvent::Takes(a) => matches!(other, TriggerEvent::Takes(b) if a == b),
            TriggerEvent::Room(a) => matches!(other, TriggerEvent::Room(b) if a == b),
            TriggerEvent::PutIntoGraveyardFrom(a) => {
                matches!(other, TriggerEvent::PutIntoGraveyardFrom(b) if a == b)
            }
            TriggerEvent::PutIntoGraveyard { from: a } => {
                matches!(other, TriggerEvent::PutIntoGraveyard { from: b } if a == b)
            }
            TriggerEvent::PutIntoExile { from: a } => {
                matches!(other, TriggerEvent::PutIntoExile { from: b } if a == b)
            }
            TriggerEvent::PermanentOrCardPutIntoExile { from: a } => {
                matches!(other, TriggerEvent::PermanentOrCardPutIntoExile { from: b } if a == b)
            }
            TriggerEvent::State(a) => {
                matches!(other, TriggerEvent::State(b) if std::ptr::eq(*a, *b))
            }
            TriggerEvent::PermanentState {
                filter: fa,
                condition: ca,
            } => matches!(
                other,
                TriggerEvent::PermanentState {
                    filter: fb,
                    condition: cb
                } if fa == fb && std::ptr::eq(*ca, *cb)
            ),
            TriggerEvent::Blocks { what: a } => {
                matches!(other, TriggerEvent::Blocks { what: b } if a == b)
            }
            TriggerEvent::BecomesBlocked { by: a } => {
                matches!(other, TriggerEvent::BecomesBlocked { by: b } if a == b)
            }
            TriggerEvent::BlocksOrBecomesBlocked { by: a } => {
                matches!(other, TriggerEvent::BlocksOrBecomesBlocked { by: b } if a == b)
            }
            TriggerEvent::EntersCounting(a) => {
                matches!(other, TriggerEvent::EntersCounting(b) if a == b)
            }
            TriggerEvent::LastCounterRemoved(a) => {
                matches!(other, TriggerEvent::LastCounterRemoved(b) if a == b)
            }
            TriggerEvent::CountersRemoved(a) => {
                matches!(other, TriggerEvent::CountersRemoved(b) if a == b)
            }
            TriggerEvent::CountersPut(a) => {
                matches!(other, TriggerEvent::CountersPut(b) if a == b)
            }
            TriggerEvent::CountersPutOnAny(a) => {
                matches!(other, TriggerEvent::CountersPutOnAny(b) if a == b)
            }
            TriggerEvent::CounterThreshold {
                kind: a,
                threshold: n,
            } => {
                matches!(other, TriggerEvent::CounterThreshold { kind: b, threshold: m }
                    if a == b && n == m)
            }
            TriggerEvent::GetsCounters(a) => {
                matches!(other, TriggerEvent::GetsCounters(b) if a == b)
            }
            TriggerEvent::Acts(a) => matches!(other, TriggerEvent::Acts(b) if a == b),
            TriggerEvent::BecomesBlockedByAtLeast(a) => {
                matches!(other, TriggerEvent::BecomesBlockedByAtLeast(b) if a == b)
            }
            TriggerEvent::Mana(a) => matches!(other, TriggerEvent::Mana(b) if a == b),
            TriggerEvent::CombatDamageToPlayersTogether(a) => {
                matches!(other, TriggerEvent::CombatDamageToPlayersTogether(b) if a == b)
            }
            TriggerEvent::LosesExactLife(a) => {
                matches!(other, TriggerEvent::LosesExactLife(b) if a == b)
            }
            TriggerEvent::Exactly(a) => matches!(other, TriggerEvent::Exactly(b) if a == b),
            TriggerEvent::ExiledFromLibrary { by: a } => {
                matches!(other, TriggerEvent::ExiledFromLibrary { by: b } if a == b)
            }
            TriggerEvent::IsDealtDamageAtLeast(a) => {
                matches!(other, TriggerEvent::IsDealtDamageAtLeast(b) if a == b)
            }
            TriggerEvent::IsDealtDamage { to, dealing } => matches!(
                other,
                TriggerEvent::IsDealtDamage { to: b, dealing: c } if to == b && dealing == c
            ),
            TriggerEvent::Enters
            | TriggerEvent::PlaysLand
            | TriggerEvent::PutOntoBattlefieldBy
            | TriggerEvent::EntersUntapped
            | TriggerEvent::EntersUnplayed
            | TriggerEvent::EntersFromOutsideHand
            | TriggerEvent::EntersAttacking
            | TriggerEvent::Dies
            | TriggerEvent::DiesOrExiled
            | TriggerEvent::DiesOrPutIntoCommandZone
            | TriggerEvent::Leaves
            | TriggerEvent::LeavesWithoutDying
            | TriggerEvent::ReturnedToHand
            | TriggerEvent::ExiledToCraft
            | TriggerEvent::Attacks
            | TriggerEvent::AttacksBattle
            | TriggerEvent::AttacksAndIsntBlocked
            | TriggerEvent::BlocksOrBecomesBlockedOnce
            | TriggerEvent::GainsLife
            | TriggerEvent::LosesLife
            | TriggerEvent::OpponentsLostLifeTogether
            | TriggerEvent::OpponentsHitTogether
            | TriggerEvent::PlayerLoses
            | TriggerEvent::CountersPutAnywhere
            | TriggerEvent::MainPhase
            | TriggerEvent::CreatesTokens
            | TriggerEvent::CreatesTokenEach
            | TriggerEvent::FinalSagaChapterResolves
            | TriggerEvent::Casts
            | TriggerEvent::CastUsingTeamwork
            | TriggerEvent::Discards
            | TriggerEvent::DiscardedByOpponent
            | TriggerEvent::BecomesTarget
            | TriggerEvent::BecomesTargetOfSpell
            | TriggerEvent::BecomesTargetOfSpellPermanent
            | TriggerEvent::PhasesIn
            | TriggerEvent::PhasesOut
            | TriggerEvent::BecomesTargetOfSpellOrAbility
            | TriggerEvent::YouBecomeTargetOfSpellOrAbility
            | TriggerEvent::YouBecomeTargetOfSpell
            | TriggerEvent::PutOntoStack
            | TriggerEvent::ChoosesTargets
            | TriggerEvent::BecomesTargetOfBackupAbility
            | TriggerEvent::PlayerOrPermanentBecomesTargetOfAbility
            | TriggerEvent::BecomeTargetOfActivatedAbility
            | TriggerEvent::AbilityTargetingOnly
            | TriggerEvent::Mutates
            | TriggerEvent::TurnedFaceUp
            | TriggerEvent::Transforms
            | TriggerEvent::EntersOrTransformsInto
            | TriggerEvent::EntersTransformed
            | TriggerEvent::BecomesMonstrous
            | TriggerEvent::BecomesRenowned
            | TriggerEvent::Fights
            | TriggerEvent::BecomesPlotted
            | TriggerEvent::CombatDamageBatch
            | TriggerEvent::CombatDamageBatchOrBattle
            | TriggerEvent::Reflexive
            | TriggerEvent::ReturnedByThis
            | TriggerEvent::Exploits
            | TriggerEvent::PlaysExiledWithThis
            | TriggerEvent::PlaysThisWay
            | TriggerEvent::Trains
            | TriggerEvent::Evolves
            | TriggerEvent::Mentors
            | TriggerEvent::BecomesTapped
            | TriggerEvent::BecomesTappedNotAttacking
            | TriggerEvent::Taps
            | TriggerEvent::DealtExcessNoncombatDamage
            | TriggerEvent::DealtExcessDamage
            | TriggerEvent::UntapsInUntapStep
            | TriggerEvent::DiesTotalingPower
            | TriggerEvent::BecomesUntapped
            | TriggerEvent::BecomesUnattached
            | TriggerEvent::Sacrifices
            | TriggerEvent::RevealFirstDraw
            | TriggerEvent::RevealFirstDrawOnYourTurn
            | TriggerEvent::RevealFirstDrawEachTurn
            | TriggerEvent::DestroyedByOpponentSpellOrAbility
            | TriggerEvent::Destroyed
            | TriggerEvent::PutIntoGraveyardByOpponent
            | TriggerEvent::PutIntoLibrary
            | TriggerEvent::PutIntoCommandZone
            | TriggerEvent::MillsBatch
            | TriggerEvent::VotingFinished
            | TriggerEvent::OpenedAttraction
            | TriggerEvent::Visited
            | TriggerEvent::VisitRoll
            | TriggerEvent::ClaimedPrize
            | TriggerEvent::DrawsChosenName
            | TriggerEvent::Miracle
            | TriggerEvent::HauntedCreatureDies
            | TriggerEvent::PutIntoGraveyardByResolving
            | TriggerEvent::ReturnedFromGraveyardToHand
            | TriggerEvent::LeavesGraveyard
            | TriggerEvent::CommitsCrime
            | TriggerEvent::RingTempts
            | TriggerEvent::RolledDice
            | TriggerEvent::DiceKept
            | TriggerEvent::NaturalMaximum
            | TriggerEvent::RollsDie
            | TriggerEvent::WinsCoinFlip
            | TriggerEvent::LosesCoinFlip
            | TriggerEvent::CumulativeUpkeepPaid
            | TriggerEvent::CumulativeUpkeepUnpaid
            | TriggerEvent::PaidAction
            | TriggerEvent::ChoosesRingBearer
            | TriggerEvent::UnlocksDoor
            | TriggerEvent::FullyUnlocksRoom
            | TriggerEvent::CastsOrCopies
            | TriggerEvent::Copies
            | TriggerEvent::Cycles
            | TriggerEvent::ExiledFromHandOrByYou => {
                std::mem::discriminant(self) == std::mem::discriminant(other)
            }
        }
    }
}

impl Eq for TriggerEvent {}

/// The entry, including step or chapter numbers where applicable. A state trigger's condition
/// is left out so its address cannot change the hash between runs.
impl std::hash::Hash for TriggerEvent {
    #[allow(clippy::too_many_lines)] // One arm per trigger event.
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        std::mem::discriminant(self).hash(h);
        match self {
            TriggerEvent::Step(step) | TriggerEvent::FirstStep(step) => step.hash(h),
            TriggerEvent::DealsDamage {
                dealing,
                to,
                at_least,
                exactly_toughness,
            } => (dealing, to, at_least, exactly_toughness).hash(h),
            TriggerEvent::ClassLevel(level) => level.hash(h),
            TriggerEvent::AbilityTriggers { cause } => cause.hash(h),
            TriggerEvent::PlayerAttacks(declared) | TriggerEvent::AttacksWith(declared) => {
                declared.hash(h);
            }
            TriggerEvent::AttacksWithAtLeast(n, filter) => (n, filter).hash(h),
            TriggerEvent::AttacksWithOther(filter)
            | TriggerEvent::ExploitsMatching(filter)
            | TriggerEvent::BecomesTargetOfSpellOf(filter)
            | TriggerEvent::BecomesTargetOfSpellPermanentOf(filter)
            | TriggerEvent::BecomesTargetOfAbilityOf(filter)
            | TriggerEvent::GainsLifeFromSpell(filter)
            | TriggerEvent::CombatDamageToPlayersTogether(filter)
            | TriggerEvent::PermanentState {
                filter,
                condition: _,
            } => filter.hash(h),
            TriggerEvent::EntersFrom(zone)
            | TriggerEvent::EntersFromOrCastFrom(zone)
            | TriggerEvent::CastsFrom(zone) => zone.hash(h),
            TriggerEvent::PlaysFrom { from, kind } => (from, kind).hash(h),
            TriggerEvent::Draws(draws) => draws.hash(h),
            TriggerEvent::SacrificedWhileCasting(keyword) => keyword.hash(h),
            TriggerEvent::Takes(designation) => designation.hash(h),
            TriggerEvent::Room(room) => room.name.hash(h),
            TriggerEvent::Chapter { first, last } => (first, last).hash(h),
            TriggerEvent::PutIntoGraveyard { from } => from.hash(h),
            TriggerEvent::ControlChanges { from } | TriggerEvent::DamagePreventedTo(from) => {
                from.hash(h);
            }
            TriggerEvent::BecomesAttached {
                to,
                no_greater_mana_value,
            } => (to, no_greater_mana_value).hash(h),
            TriggerEvent::EntersAttached(host) => host.hash(h),
            TriggerEvent::PutIntoGraveyardFrom(from)
            | TriggerEvent::PutIntoExile { from }
            | TriggerEvent::PermanentOrCardPutIntoExile { from } => from.hash(h),
            TriggerEvent::Blocks { what: by }
            | TriggerEvent::BecomesBlocked { by }
            | TriggerEvent::BlocksOrBecomesBlocked { by } => {
                by.hash(h);
            }
            TriggerEvent::LastCounterRemoved(kind)
            | TriggerEvent::EntersCounting(kind)
            | TriggerEvent::CountersRemoved(kind)
            | TriggerEvent::GetsCounters(kind) => {
                kind.hash(h);
            }
            TriggerEvent::CounterThreshold { kind, threshold } => {
                kind.hash(h);
                threshold.hash(h);
            }
            TriggerEvent::CountersPut(kind) | TriggerEvent::CountersPutOnAny(kind) => kind.hash(h),
            TriggerEvent::Acts(acts) => acts.hash(h),
            TriggerEvent::Exactly(exact) => exact.hash(h),
            TriggerEvent::Mana(event) => event.hash(h),
            TriggerEvent::ExiledFromLibrary { by } => by.hash(h),
            TriggerEvent::BecomesBlockedByAtLeast(n)
            | TriggerEvent::IsDealtDamageAtLeast(n)
            | TriggerEvent::LosesExactLife(n)
            | TriggerEvent::RolledNatural(n)
            | TriggerEvent::RolledAtLeast(n)
            | TriggerEvent::RolledValue(n)
            | TriggerEvent::RolledNthDie(n) => n.hash(h),
            TriggerEvent::RolledDieInRange { min, max } => (min, max).hash(h),
            TriggerEvent::IsDealtDamage { to, dealing } => (to, dealing).hash(h),
            TriggerEvent::Enters
            | TriggerEvent::PlaysLand
            | TriggerEvent::PutOntoBattlefieldBy
            | TriggerEvent::EntersUntapped
            | TriggerEvent::EntersUnplayed
            | TriggerEvent::EntersFromOutsideHand
            | TriggerEvent::EntersAttacking
            | TriggerEvent::Dies
            | TriggerEvent::DiesOrExiled
            | TriggerEvent::DiesOrPutIntoCommandZone
            | TriggerEvent::Leaves
            | TriggerEvent::LeavesWithoutDying
            | TriggerEvent::ReturnedToHand
            | TriggerEvent::ExiledToCraft
            | TriggerEvent::Attacks
            | TriggerEvent::AttacksBattle
            | TriggerEvent::AttacksAndIsntBlocked
            | TriggerEvent::BlocksOrBecomesBlockedOnce
            | TriggerEvent::GainsLife
            | TriggerEvent::LosesLife
            | TriggerEvent::OpponentsLostLifeTogether
            | TriggerEvent::OpponentsHitTogether
            | TriggerEvent::PlayerLoses
            | TriggerEvent::CountersPutAnywhere
            | TriggerEvent::MainPhase
            | TriggerEvent::CreatesTokens
            | TriggerEvent::CreatesTokenEach
            | TriggerEvent::FinalSagaChapterResolves
            | TriggerEvent::Casts
            | TriggerEvent::CastUsingTeamwork
            | TriggerEvent::Discards
            | TriggerEvent::DiscardedByOpponent
            | TriggerEvent::BecomesTarget
            | TriggerEvent::BecomesTargetOfSpell
            | TriggerEvent::BecomesTargetOfSpellPermanent
            | TriggerEvent::PhasesIn
            | TriggerEvent::PhasesOut
            | TriggerEvent::BecomesTargetOfSpellOrAbility
            | TriggerEvent::YouBecomeTargetOfSpellOrAbility
            | TriggerEvent::YouBecomeTargetOfSpell
            | TriggerEvent::PutOntoStack
            | TriggerEvent::ChoosesTargets
            | TriggerEvent::BecomesTargetOfBackupAbility
            | TriggerEvent::PlayerOrPermanentBecomesTargetOfAbility
            | TriggerEvent::BecomeTargetOfActivatedAbility
            | TriggerEvent::AbilityTargetingOnly
            | TriggerEvent::Mutates
            | TriggerEvent::TurnedFaceUp
            | TriggerEvent::Transforms
            | TriggerEvent::EntersOrTransformsInto
            | TriggerEvent::EntersTransformed
            | TriggerEvent::BecomesMonstrous
            | TriggerEvent::BecomesRenowned
            | TriggerEvent::Fights
            | TriggerEvent::BecomesPlotted
            | TriggerEvent::Reflexive
            | TriggerEvent::ReturnedByThis
            | TriggerEvent::Exploits
            | TriggerEvent::PlaysExiledWithThis
            | TriggerEvent::PlaysThisWay
            | TriggerEvent::Trains
            | TriggerEvent::Evolves
            | TriggerEvent::Mentors
            | TriggerEvent::BecomesTapped
            | TriggerEvent::BecomesTappedNotAttacking
            | TriggerEvent::Taps
            | TriggerEvent::DealtExcessNoncombatDamage
            | TriggerEvent::DealtExcessDamage
            | TriggerEvent::UntapsInUntapStep
            | TriggerEvent::DiesTotalingPower
            | TriggerEvent::BecomesUntapped
            | TriggerEvent::BecomesUnattached
            | TriggerEvent::Sacrifices
            | TriggerEvent::CombatDamageBatch
            | TriggerEvent::CombatDamageBatchOrBattle
            | TriggerEvent::RevealFirstDraw
            | TriggerEvent::RevealFirstDrawOnYourTurn
            | TriggerEvent::RevealFirstDrawEachTurn
            | TriggerEvent::DestroyedByOpponentSpellOrAbility
            | TriggerEvent::Destroyed
            | TriggerEvent::PutIntoGraveyardByOpponent
            | TriggerEvent::PutIntoLibrary
            | TriggerEvent::PutIntoCommandZone
            | TriggerEvent::MillsBatch
            | TriggerEvent::VotingFinished
            | TriggerEvent::OpenedAttraction
            | TriggerEvent::Visited
            | TriggerEvent::VisitRoll
            | TriggerEvent::ClaimedPrize
            | TriggerEvent::DrawsChosenName
            | TriggerEvent::Miracle
            | TriggerEvent::HauntedCreatureDies
            | TriggerEvent::PutIntoGraveyardByResolving
            | TriggerEvent::ReturnedFromGraveyardToHand
            | TriggerEvent::LeavesGraveyard
            | TriggerEvent::CommitsCrime
            | TriggerEvent::RingTempts
            | TriggerEvent::RolledDice
            | TriggerEvent::DiceKept
            | TriggerEvent::NaturalMaximum
            | TriggerEvent::RollsDie
            | TriggerEvent::WinsCoinFlip
            | TriggerEvent::LosesCoinFlip
            | TriggerEvent::CumulativeUpkeepPaid
            | TriggerEvent::CumulativeUpkeepUnpaid
            | TriggerEvent::PaidAction
            | TriggerEvent::ChoosesRingBearer
            | TriggerEvent::UnlocksDoor
            | TriggerEvent::FullyUnlocksRoom
            | TriggerEvent::CastsOrCopies
            | TriggerEvent::Copies
            | TriggerEvent::Cycles
            | TriggerEvent::ExiledFromHandOrByYou
            | TriggerEvent::State(_) => {}
        }
    }
}
