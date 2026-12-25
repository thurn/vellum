//! Which objects a rule change names ([`Governed::about`]).

use super::Governed;
use crate::effect::Objects;

impl Governed {
    /// The objects this is about, if it names some: "this creature" of "This creature can't
    /// block.", "target creature" of "Target creature must be blocked this turn if able."
    pub const fn about(&self) -> Option<Objects> {
        match *self {
            Governed::ActivateLoyaltyAbilities(objects)
            | Governed::ActivateAbilitiesOf(objects)
            | Governed::Block(objects)
            | Governed::UntapInUntapStep(objects)
            | Governed::UntapDuringUntapStepOf { objects, .. }
            | Governed::BlockAnyNumber(objects)
            | Governed::Attack {
                attackers: objects, ..
            }
            | Governed::Counter(objects)
            | Governed::MustBlock(objects)
            | Governed::MustBeBlocked(objects)
            | Governed::BeBlocked(objects)
            | Governed::BlockedBy {
                attackers: objects, ..
            }
            | Governed::AssignsCombatDamage {
                creatures: objects, ..
            }
            | Governed::BlocksOnly {
                blockers: objects, ..
            }
            | Governed::BlocksIfAble {
                blockers: objects, ..
            }
            | Governed::AttackDespiteDefender(objects)
            | Governed::MustAttack(objects)
            | Governed::BlocksAnyIfAble(objects)
            | Governed::AttacksPlayerIfAble(objects)
            | Governed::AttacksOthersIfAble(objects)
            | Governed::Alone {
                creatures: objects, ..
            }
            | Governed::AttackOrBlock(objects)
            | Governed::AttackYouOrYourPlaneswalkers(objects)
            | Governed::StationsWith {
                creatures: objects, ..
            }
            | Governed::CrewsWith {
                creatures: objects, ..
            }
            | Governed::LegendRule(objects)
            | Governed::RemoveDamageInCleanup(objects)
            | Governed::TurnFaceUp(objects)
            | Governed::BeAttacked(objects)
            | Governed::BeSacrificed(objects)
            | Governed::BecomeSuspected(objects)
            | Governed::UmbraArmor(objects)
            | Governed::IgnoreHexproof(objects)
            | Governed::TriggerWard(objects) => Some(objects),
            Governed::CastSpells(_)
            | Governed::SpellCap { .. }
            | Governed::CastNamed(_)
            | Governed::CastFromZone { .. }
            | Governed::EnterFromZone { .. }
            | Governed::TakeStep(_)
            | Governed::ActivateAbilities { .. }
            | Governed::CounterAny
            | Governed::PreventDamage { .. }
            | Governed::SpellCosts { .. }
            | Governed::AbilityCosts(_)
            | Governed::AbilityCostsBy { .. }
            | Governed::AlternativeCost { .. }
            | Governed::GrantWarp { .. }
            | Governed::CollectEvidenceInstead { .. }
            | Governed::KeyedCost { .. }
            | Governed::GrantPayment { .. }
            | Governed::LifeForMana(_)
            | Governed::GrantEmerge { .. }
            | Governed::Player(_)
            | Governed::Goaded
            | Governed::CombatLimit { .. }
            | Governed::AttackCost(_)
            | Governed::AttackCostWithPlaneswalkers(_)
            | Governed::BlockCost(_)
            | Governed::MaximumHandSize(_)
            | Governed::ExtraLandPlays(_)
            | Governed::PayLifeFromLibrary
            | Governed::PlayLandsFrom(_)
            | Governed::CastFromLibraryTop { .. }
            | Governed::CastFromLibraryTopOnceEachTurn { .. }
            | Governed::PlotFromLibraryTop
            | Governed::CastFromGraveyard { .. }
            | Governed::CastOnceFromGraveyard { .. }
            | Governed::TriggersAgain { .. }
            | Governed::EnteringCausesNoTriggers(_)
            | Governed::CastExiledWithThis { .. }
            | Governed::UntapAtMost { .. }
            | Governed::PlayFromExile { .. }
            | Governed::SpendAnyTypeToCast(_)
            | Governed::SpendAsAnyColorToCast(_)
            | Governed::SpendAsAnyColor(_) => None,
        }
    }
}
