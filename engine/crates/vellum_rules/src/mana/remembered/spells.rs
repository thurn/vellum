//! Which spells restricted mana may be spent on, by the filter of its restriction.
//!
//! Implements: none. The module above declares the rules of restricted mana.

use vellum_card::{CastingOption, Castings, Filter};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::reference::Spell;

use crate::card::{Face, FaceIx, Words};
use crate::casting::start;
use crate::continuous::rule_change::{self, Spelled};
use crate::keywords::flashback;
use crate::layout::{Layout, Small};
use crate::state::State;
use crate::table::GameTable;

/// Whether mana under a restriction to the spells `filter` accepts may pay for a spell cast as
/// `spell`, before the mana is known: a part that reads the value the mana's source chose
/// ([`Filter::Chosen`]) may pass, as each source of such mana chose its own. The payment
/// reads that value of each mana it spends ([`super::Paying::accepts`]).
pub(crate) fn may_pay_for(filter: Filter, spell: &Face, spelled: Option<&Spelled>) -> bool {
    let may = |f: Filter| may_pay_for(f, spell, spelled);
    // Flashback is no characteristic a face alone says: an effect may give it, which
    // [`has_flashback`] reads of the card as the mana is paid.
    // The face alone cannot identify a commander or a card's owner. Paying::accepts
    // checks the actual slot and caster before the mana can be spent.
    if matches!(
        filter,
        Filter::HasFlashback
            | Filter::Commander
            | Filter::Owned(vellum_card::Players::You | vellum_card::Players::EachOpponent)
            | Filter::Not(Filter::Owned(
                vellum_card::Players::You | vellum_card::Players::EachOpponent
            ))
    ) || filter == Filter::YOUR_COMMANDER_CARD
    {
        return true;
    }
    if !filter.reads_chosen() {
        return rule_change::accepts_spelled(filter, spell, spelled, 0);
    }
    match filter {
        Filter::Chosen(_) | Filter::Not(_) => true,
        Filter::All(fs) => fs.iter().all(|&f| may(f)),
        Filter::AnyOf(fs) => fs.iter().any(|&f| may(f)),
        other @ (Filter::Any
        | Filter::Types(_)
        | Filter::Supertypes(_)
        | Filter::Historic
        | Filter::SubtypeWord(_)
        | Filter::ColorWords(_)
        | Filter::Colorless
        | Filter::SharesColorWithThis
        | Filter::Colored
        | Filter::ColorNotedInDraft(_)
        | Filter::CreatureTypeNotedInDraft(_)
        | Filter::CreatureTypeCountAtLeast(_)
        | Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::OwnedByController
        | Filter::Tapped
        | Filter::Attacking
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::AttackingPlayerOrPlaneswalkers(_)
        | Filter::AttackingAlone
        | Filter::AttackingAnotherPlayerThan(_)
        | Filter::AttackingPlayer(_)
        | Filter::ProtectedBy(_)
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked
        | Filter::EnteredThisTurn
        | Filter::CameUnderControlThisTurn
        | Filter::PutIntoGraveyardThisCombat
        | Filter::PutIntoGraveyardThisTurn { .. }
        | Filter::DiscardedByYouThisTurn
        | Filter::ExiledWithCardsNamed(_)
        | Filter::GraveArrival(_)
        | Filter::DealtDamageThisTurn
        | Filter::DealtNoncombatDamageThisTurn
        | Filter::WasCast
        | Filter::CastThisTurnByYou
        | Filter::RepresentedByCard
        | Filter::PaidWithManaFrom(_)
        | Filter::SpellCastOrdinalThisTurn(_)
        | Filter::HasDealtDamage
        | Filter::HasDealtCombatDamage
        | Filter::DealtDamageAsSourceThisTurn
        | Filter::DealtDamageByMatchingThisTurn(_)
        | Filter::ControlledByDealtCombatDamageBy { .. }
        | Filter::BlockedOrBlockedByMatchingThisTurn(_)
        | Filter::DealtCombatDamageToYouThisTurn
        | Filter::AttackedYouThisTurn
        | Filter::DealtDamageToYouThisTurn
        | Filter::EnteredSinceYourLastTurnEnded
        | Filter::EnteredUnderYouThisTurn
        | Filter::PutPlusOneCounterOnThisTurn
        | Filter::PutCounterOnThisTurn
        | Filter::AttackedThisCombat
        | Filter::EnlistedThisCombat
        | Filter::TurnedUpThisTurn
        | Filter::Past(_)
        | Filter::ActivatedThisTurn
        | Filter::CouldHaveAttackedThisTurn
        | Filter::BlockedThisTurn
        | Filter::AttackedThisTurn
        | Filter::AttackedOrBlockedSinceYourLastUpkeep
        | Filter::WithCounter(_)
        | Filter::CountersAtLeast(..)
        | Filter::Token
        | Filter::Commander
        | Filter::NameFirstPrintedIn(_)
        | Filter::Named(_)
        | Filter::NameNotedInDraft(_)
        | Filter::SameNameAs(_)
        | Filter::SameNameAsSplicedOnto(_)
        | Filter::SharesCardTypeWith(_)
        | Filter::SharesCreatureTypeWithObjects(_)
        | Filter::SharesColorWithObjects(_)
        | Filter::SharesOneOf(..)
        | Filter::CouldBeTargetedBy(_)
        | Filter::LastCardDrawnThisTurn
        | Filter::TargetedByAbilityOf(_)
        | Filter::EnchantableByAll(_)
        | Filter::CouldEnchant(_)
        | Filter::AttachedTo(_)
        | Filter::AttachedToPlayer(_)
        | Filter::InCombatWith(..)
        | Filter::AttackingSameAs(_)
        | Filter::OneOf(_)
        | Filter::CreatedWithThis
        | Filter::ChosenNumberIs(_)
        | Filter::Stat { .. }
        | Filter::ManaCostIs(_)
        | Filter::ManaCostHasX
        | Filter::ManaCostHasColor(_)
        | Filter::HasPhyrexianMana
        | Filter::Keywords(_)
        | Filter::HasWarp
        | Filter::HasForetell
        | Filter::WasKicked
        | Filter::Warped
        | Filter::Foretold
        | Filter::Suspended
        | Filter::Goaded
        | Filter::Renowned
        | Filter::Stickered(_)
        | Filter::Suspected
        | Filter::Prepared
        | Filter::Greatest(..)
        | Filter::SameNameAsSpellCastThisTurn
        | Filter::GreatestOfController(..)
        | Filter::GreatestAmong(..)
        | Filter::ControllerControls(_)
        | Filter::ControllerHasAtMost(..)
        | Filter::LeastOfController(..)
        | Filter::Least(..)
        | Filter::SharesNameWithAnother(_)
        | Filter::SharesCreatureTypeWith(_)
        | Filter::SharesColorWith(_)
        | Filter::SharesColorWithLibraryTop
        | Filter::SharesMostCommonColor
        | Filter::SharesColorWithLastSpellCast
        | Filter::SharesColorWithActivationMana
        | Filter::SharesLandTypeWith(_)
        | Filter::Unpaired
        | Filter::RingBearer(_)
        | Filter::FaceDown
        | Filter::Transformed
        | Filter::Nameless
        | Filter::Saddled
        | Filter::HasFlashback
        | Filter::HasFreerunning
        | Filter::HasDisguise
        | Filter::HasMadness
        | Filter::HasMorph
        | Filter::HasProtection
        | Filter::HasPartner
        | Filter::HasAwaken
        | Filter::HasMutate
        | Filter::HasCascade
        | Filter::HasDisturb
        | Filter::HasEmbalm
        | Filter::HasEternalize
        | Filter::HasKicker
        | Filter::HasCycling
        | Filter::HasUnearth
        | Filter::HasLevelUp
        | Filter::HasModular
        | Filter::HasFading
        | Filter::HasCumulativeUpkeep
        | Filter::HasSuspend
        | Filter::CommanderKeyword(_)
        | Filter::HasAdventure
        | Filter::EnchantsCreature
        | Filter::DoubleFaced
        | Filter::Modal
        | Filter::CastFrom(_)
        | Filter::CrewedByThisThisTurn
        | Filter::BandedWithThis
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::CrewedThisThisTurn
        | Filter::DealtDamageByThisThisTurn
        | Filter::Modified
        | Filter::Equipped
        | Filter::EquippedWith(_)
        | Filter::Enchanted { .. }
        | Filter::EnchantedByYou
        | Filter::Multicolored
        | Filter::ColorCount(_)
        | Filter::EnchantedByAnother
        | Filter::SharesCreatureTypeWithThis
        | Filter::HasActivatedAbility
        | Filter::HasNonManaActivatedAbility
        | Filter::HasTapAbility
        | Filter::HasRampage
        | Filter::HasManaAbility
        | Filter::CouldProduceColorless
        | Filter::WithToxic
        | Filter::NoAbilities
        | Filter::Targets { .. }
        | Filter::InZone(_)) => rule_change::accepts_spelled(other, spell, spelled, 0),
    }
}

/// Whether the spell of `card` cast as `face` passes `filter`, which reads the value numbered
/// `chosen` ([`ChosenValue::number`]) that the mana's source had chosen as it made the mana:
/// Cavern of Souls' "creature spell of the chosen type" (see [CR 106.6]): "Some spells or
/// abilities that produce mana restrict how that mana can be spent". A changeling is every
/// creature type. The spell's own characteristics are read, as any restriction reads them.
///
/// [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066
#[cold]
#[inline(never)]
pub(super) fn spell_has_chosen(
    t: &GameTable,
    filter: Filter,
    card: impl crate::ids::CardId,
    face: FaceIx,
    spell: &Face,
    spelled: Option<&Spelled>,
    (chosen, words): (u8, &Words),
) -> bool {
    let passes = |f: Filter| spell_has_chosen(t, f, card, face, spell, spelled, (chosen, words));
    match filter {
        Filter::Chosen(kind) => {
            ChosenValue::<Small>::of_number(kind, chosen.into()).is_some_and(|v| {
                v.is_of(
                    t,
                    spelled.map_or(spell.types, |c| c.types),
                    spelled.map_or_else(|| spell.defined_colors(), |c| c.colors),
                    spelled.map_or_else(|| t.face_subtypes(card, face), |c| c.subtypes),
                )
            })
        }
        Filter::Not(f) => !passes(*f),
        Filter::All(fs) => fs.iter().all(|&f| passes(f)),
        Filter::AnyOf(fs) => fs.iter().any(|&f| passes(f)),
        other @ (Filter::Any
        | Filter::Types(_)
        | Filter::Supertypes(_)
        | Filter::Historic
        | Filter::SubtypeWord(_)
        | Filter::ColorWords(_)
        | Filter::Colorless
        | Filter::SharesColorWithThis
        | Filter::Colored
        | Filter::ColorNotedInDraft(_)
        | Filter::CreatureTypeNotedInDraft(_)
        | Filter::CreatureTypeCountAtLeast(_)
        | Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::OwnedByController
        | Filter::Tapped
        | Filter::Attacking
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::AttackingPlayerOrPlaneswalkers(_)
        | Filter::AttackingAlone
        | Filter::AttackingAnotherPlayerThan(_)
        | Filter::AttackingPlayer(_)
        | Filter::ProtectedBy(_)
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked
        | Filter::EnteredThisTurn
        | Filter::CameUnderControlThisTurn
        | Filter::PutIntoGraveyardThisCombat
        | Filter::PutIntoGraveyardThisTurn { .. }
        | Filter::DiscardedByYouThisTurn
        | Filter::ExiledWithCardsNamed(_)
        | Filter::GraveArrival(_)
        | Filter::DealtDamageThisTurn
        | Filter::DealtNoncombatDamageThisTurn
        | Filter::WasCast
        | Filter::CastThisTurnByYou
        | Filter::RepresentedByCard
        | Filter::PaidWithManaFrom(_)
        | Filter::SpellCastOrdinalThisTurn(_)
        | Filter::HasDealtDamage
        | Filter::HasDealtCombatDamage
        | Filter::DealtDamageAsSourceThisTurn
        | Filter::DealtDamageByMatchingThisTurn(_)
        | Filter::ControlledByDealtCombatDamageBy { .. }
        | Filter::BlockedOrBlockedByMatchingThisTurn(_)
        | Filter::DealtCombatDamageToYouThisTurn
        | Filter::AttackedYouThisTurn
        | Filter::DealtDamageToYouThisTurn
        | Filter::EnteredSinceYourLastTurnEnded
        | Filter::EnteredUnderYouThisTurn
        | Filter::PutPlusOneCounterOnThisTurn
        | Filter::PutCounterOnThisTurn
        | Filter::AttackedThisCombat
        | Filter::EnlistedThisCombat
        | Filter::TurnedUpThisTurn
        | Filter::Past(_)
        | Filter::ActivatedThisTurn
        | Filter::CouldHaveAttackedThisTurn
        | Filter::BlockedThisTurn
        | Filter::AttackedThisTurn
        | Filter::AttackedOrBlockedSinceYourLastUpkeep
        | Filter::WithCounter(_)
        | Filter::CountersAtLeast(..)
        | Filter::Token
        | Filter::Commander
        | Filter::NameFirstPrintedIn(_)
        | Filter::Named(_)
        | Filter::NameNotedInDraft(_)
        | Filter::SameNameAs(_)
        | Filter::SameNameAsSplicedOnto(_)
        | Filter::SharesCardTypeWith(_)
        | Filter::SharesCreatureTypeWithObjects(_)
        | Filter::SharesColorWithObjects(_)
        | Filter::SharesOneOf(..)
        | Filter::CouldBeTargetedBy(_)
        | Filter::LastCardDrawnThisTurn
        | Filter::TargetedByAbilityOf(_)
        | Filter::EnchantableByAll(_)
        | Filter::CouldEnchant(_)
        | Filter::AttachedTo(_)
        | Filter::AttachedToPlayer(_)
        | Filter::InCombatWith(..)
        | Filter::AttackingSameAs(_)
        | Filter::OneOf(_)
        | Filter::CreatedWithThis
        | Filter::ChosenNumberIs(_)
        | Filter::Stat { .. }
        | Filter::ManaCostIs(_)
        | Filter::ManaCostHasX
        | Filter::ManaCostHasColor(_)
        | Filter::HasPhyrexianMana
        | Filter::Keywords(_)
        | Filter::HasWarp
        | Filter::HasForetell
        | Filter::WasKicked
        | Filter::Warped
        | Filter::Foretold
        | Filter::Suspended
        | Filter::Goaded
        | Filter::Renowned
        | Filter::Stickered(_)
        | Filter::Suspected
        | Filter::Prepared
        | Filter::Greatest(..)
        | Filter::SameNameAsSpellCastThisTurn
        | Filter::GreatestOfController(..)
        | Filter::GreatestAmong(..)
        | Filter::ControllerControls(_)
        | Filter::ControllerHasAtMost(..)
        | Filter::LeastOfController(..)
        | Filter::Least(..)
        | Filter::SharesNameWithAnother(_)
        | Filter::SharesCreatureTypeWith(_)
        | Filter::SharesColorWith(_)
        | Filter::SharesColorWithLibraryTop
        | Filter::SharesMostCommonColor
        | Filter::SharesColorWithLastSpellCast
        | Filter::SharesColorWithActivationMana
        | Filter::SharesLandTypeWith(_)
        | Filter::Unpaired
        | Filter::RingBearer(_)
        | Filter::FaceDown
        | Filter::Transformed
        | Filter::Nameless
        | Filter::Saddled
        | Filter::HasFlashback
        | Filter::HasFreerunning
        | Filter::HasDisguise
        | Filter::HasMadness
        | Filter::HasMorph
        | Filter::HasProtection
        | Filter::HasPartner
        | Filter::HasAwaken
        | Filter::HasMutate
        | Filter::HasCascade
        | Filter::HasDisturb
        | Filter::HasEmbalm
        | Filter::HasEternalize
        | Filter::HasKicker
        | Filter::HasCycling
        | Filter::HasUnearth
        | Filter::HasLevelUp
        | Filter::HasModular
        | Filter::HasFading
        | Filter::HasCumulativeUpkeep
        | Filter::HasSuspend
        | Filter::CommanderKeyword(_)
        | Filter::HasAdventure
        | Filter::EnchantsCreature
        | Filter::DoubleFaced
        | Filter::Modal
        | Filter::CastFrom(_)
        | Filter::CrewedByThisThisTurn
        | Filter::BandedWithThis
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::CrewedThisThisTurn
        | Filter::DealtDamageByThisThisTurn
        | Filter::Modified
        | Filter::Equipped
        | Filter::EquippedWith(_)
        | Filter::Enchanted { .. }
        | Filter::EnchantedByYou
        | Filter::Multicolored
        | Filter::ColorCount(_)
        | Filter::EnchantedByAnother
        | Filter::SharesCreatureTypeWithThis
        | Filter::HasActivatedAbility
        | Filter::HasNonManaActivatedAbility
        | Filter::HasTapAbility
        | Filter::HasRampage
        | Filter::HasManaAbility
        | Filter::CouldProduceColorless
        | Filter::WithToxic
        | Filter::NoAbilities
        | Filter::Targets { .. }
        | Filter::InZone(_)) => rule_change::accepts_through(other, spell, spelled, 0, words),
    }
}

/// Whether the spell paid for has flashback, for mana to be spent "only to cast spells with
/// flashback" (see [CR 702.34a]): "'Flashback [cost]' means 'You may cast this card from your
/// graveyard if the resulting spell is an instant or sorcery spell by paying [cost] rather than
/// paying its mana cost'". It need not be cast for that cost. It has flashback if its face prints
/// it, or if an effect gave it: on the stack (`object`), the permission it was cast under says
/// so, and before it is there (`card_at`, cast with `costs`), the permission it would be cast
/// under, which a graveyard cost of the card's own takes the place of. A flashback the card has
/// only under a condition (see [`Face::flashback_only_if`]) counts only as the card is cast for
/// that cost, which is offered only while the condition holds.
///
/// [CR 702.34a]: https://yawgatog.com/resources/magic-rules/#R70234a
#[cold]
#[inline(never)]
pub(super) fn has_flashback<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    (spell, face): (&Face, FaceIx),
    costs: Castings,
    object: Option<Spell<L>>,
    card_at: Option<L::Slot>,
) -> bool {
    let printed = spell.casting.iter().any(|option| {
        matches!(
            option,
            CastingOption::Flashback { .. } | CastingOption::FlashbackMinX { .. }
        )
    });
    printed
        && (!spell.cast_condition_of_flashback
            || card_at.is_some() && costs.pays_printed_flashback(spell))
        || object.is_some_and(|object| flashback::paid(s, object.into()))
        || card_at.is_some() && costs.pays_granted_flashback(t.keyed_grants())
        || card_at.is_some_and(|slot| {
            let player = (s.controller_or_owner(slot)).unwrap_or_else(|| s.turn().active());
            !(costs.paid(spell, t.keyed_grants())).any(vellum_card::CastingOption::from_graveyard)
                && start::permission(s, t, player, slot, face)
                    .is_some_and(|permission| permission.terms.is_flashback())
        })
}
