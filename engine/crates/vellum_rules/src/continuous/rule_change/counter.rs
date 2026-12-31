//! Rules that protect spells and abilities controlled by an affected player.
//!
//! Implements: none. Reads rule changes when a spell would be countered.

use vellum_card::{Comparison, Stat, StatValue};
use vellum_card::{Filter, Governed, Objects, RuleChange, Words};
use vellum_kernel::effects::{Affects, Payload};
use vellum_kernel::reference::Spell;

use super::{
    Evaluate, GameTable, Layout, RuleKind, Rules, Seat, State, filter, maker_of,
    own_condition_holds, player_rules_of,
};

/// Whether the spell `spell` can't be countered (see [CR 701.6a]): "To counter a spell or ability
/// means to cancel it, removing it from the stack." A prohibition beats what would counter
/// it (see [CR 101.2]): "When a rule or effect allows or directs something to happen, and another
/// effect states that it can't happen, the "can't" effect takes precedence." Its own static
/// ability may say so, another rule may protect its controller's spells, or the mana spent
/// on it may protect it (see [CR 106.6]): "Some spells or abilities that
/// produce mana ... have an additional effect that affects the spell or ability that mana is
/// spent on".
///
/// [CR 701.6a]: https://yawgatog.com/resources/magic-rules/#R7016a
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
/// [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066
#[inline]
pub(crate) fn cant_be_countered<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spell: Spell<L>,
    by: Option<Spell<L>>,
) -> bool {
    let of_kind = t.rules_of(RuleKind::CantBeCountered);
    if of_kind.is_empty() {
        return false;
    }
    countered_never(s, t, spell, by, of_kind)
}

/// [`cant_be_countered`] in a game whose cards can say it: whether the spell is on the stack
/// and a rule on the spell itself or one on its controller protects it.
#[cold]
#[inline(never)]
fn countered_never<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spell: Spell<L>,
    by: Option<Spell<L>>,
    of_kind: Rules,
) -> bool {
    let Some(entry) = s.spell_entry(spell) else {
        return false;
    };
    let by_controller = t.rules_of(RuleKind::SpellsCantBeCountered);
    let of_spell = of_kind.without(by_controller);
    if !s.effect_rules_on(spell.into()).common(of_spell).is_empty() {
        return true;
    }
    let slot = spell.slot();
    let own = s.definition(slot).rules(t).common(of_spell);
    own.iter().any(|id| own_condition_holds(s, t, slot, id))
        || (!by_controller.is_empty()
            && protects_spell(s, t, spell, by, entry.controller(), by_controller))
}

/// Whether a rule protects the spell as it exists on the stack (see CR 701.6a).
fn protects_spell<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spell: Spell<L>,
    by: Option<Spell<L>>,
    controller: Seat,
    of_kind: Rules,
) -> bool {
    // A spell can change controllers. "Spells you cast" still refers to the caster
    // (see CR 112.2), while "spells you control" follows the new controller.
    let caster = s.spell_taken_from(spell.slot()).unwrap_or(controller);
    let active = s
        .rules_for(controller)
        .union(s.rules_for(caster))
        .common(of_kind);
    let affected = |rule: &RuleChange| {
        if let Governed::Counter(Objects::All { filter, .. }) = rule.what
            && (filter == Filter::WasCast
                || matches!(filter, Filter::All(parts) if parts.contains(&Filter::WasCast)))
        {
            caster
        } else {
            controller
        }
    };
    if active.is_empty() {
        return false;
    }

    let matches = |rule: &RuleChange, you, words: &Words| {
        if let Governed::CounterAny = rule.what {
            true
        } else if let Governed::Counter(Objects::All { filter, .. }) = rule.what {
            matches_spell(filter, s, t, spell, you, words)
        } else if let Governed::CounterBy {
            objects: Objects::All { filter, .. },
            by: countering,
        } = rule.what
        {
            // An ability countering it is no spell, so this rule does not stop it.
            by.is_some_and(|by| {
                matches_spell(filter, s, t, spell, you, words)
                    && matches_spell(countering, s, t, by, you, words)
            })
        } else {
            unreachable!("a rule that protects a player's spells")
        }
    };
    s.effects().iter().any(|effect| {
        matches!(effect.payload, Payload::Rule(id)
            if active.contains(id) && effect.affected == Affects::Player(affected(t.rule(id)))
                && matches(t.rule(id), affected(t.rule(id)), &Words::NONE))
    }) || s.permanents_with_derived().any(|(slot, derived)| {
        let made = player_rules_of(s, t, slot).common(active);
        made.iter().any(|id| {
            let rule = t.rule(id);
            if !filter::is_for(&rule.players, affected(rule), derived.controller)
                || !matches(rule, derived.controller, &s.words_of(slot))
            {
                return false;
            }
            let maker = maker_of(s, t, slot, id);
            #[cfg(debug_assertions)]
            if let Some((_, ability)) = maker {
                crate::coverage::hit(ability);
            }
            maker.is_some()
        })
    })
}

/// Whether a rule in force keeps the abilities `controller` controls from being countered, as
/// "Spells and abilities can't be countered." does (see CR 701.6a). The layers give the rules
/// in force only from permanents that have their abilities, and this one reads nothing of the
/// ability.
#[inline]
pub(crate) fn protects_abilities<L: Layout>(s: &State<L>, t: &GameTable, controller: Seat) -> bool {
    let of_kind = t.rules_of(RuleKind::SpellsCantBeCountered);
    !of_kind.is_empty()
        && (s.rules_for(controller).common(of_kind).iter())
            .any(|id| matches!(t.rule(id).what, Governed::CounterAny))
}

/// Read color from the spell's derived characteristics, including effects that reach the
/// stack and characteristic-defining abilities such as devoid (see CR 702.114a).
#[allow(
    clippy::too_many_lines,
    reason = "one exhaustive match, a line per filter"
)]
fn matches_spell<L: Layout>(
    filter: Filter,
    s: &State<L>,
    t: &GameTable,
    spell: Spell<L>,
    you: Seat,
    words: &Words,
) -> bool {
    let matches = |&filter| matches_spell(filter, s, t, spell, you, words);
    match filter {
        Filter::ColorWords(colors) => s.colors(t, spell.slot()).intersects(colors.read(words)),
        Filter::Not(inner) => !matches(inner),
        Filter::All(filters) => filters.iter().all(matches),
        Filter::AnyOf(filters) => filters.iter().any(matches),
        Filter::Any
        | Filter::Keywords(_)
        | Filter::WasCast
        | Filter::CastThisTurnByYou
        | Filter::RepresentedByCard
        | Filter::PaidWithManaFrom(_)
        | Filter::SpellCastOrdinalThisTurn(_)
        | Filter::Types(_)
        | Filter::Supertypes(_)
        | Filter::Historic
        | Filter::SubtypeWord(_)
        | Filter::Colorless
        | Filter::SharesColorWithThis
        | Filter::Colored
        | Filter::ColorNotedInDraft(_)
        | Filter::CreatureTypeNotedInDraft(_)
        | Filter::CreatureTypeCountAtLeast(_)
        | Filter::ColorCount(_)
        | Filter::NameFirstPrintedIn(_)
        | Filter::Named(_) | Filter::NameNotedInDraft(_)
        | Filter::ManaCostIs(_)
        | Filter::ManaCostHasX
        | Filter::ManaCostHasColor(_)
        | Filter::HasPhyrexianMana
        | Filter::HasAdventure
        | Filter::EnchantsCreature
        | Filter::HasFreerunning
        | Filter::HasForetell
        | Filter::HasAwaken
        | Filter::HasMutate
        | Filter::HasCascade
        | Filter::HasCycling
        | Filter::Stat {
            stat: Stat::ManaValue,
            cmp: Comparison::AtMost,
            value: StatValue::Number(_),
        }
        // The power it has on the stack: an ability that defines it works there (see CR 604.3),
        // and an effect on creatures, which are permanents, does not reach it (see CR 109.2).
        | Filter::Stat {
            stat: Stat::Power,
            value: StatValue::Number(_),
            ..
        } => filter.matches(s, t, spell.slot(), you, words),
        Filter::Whose(_)
        | Filter::Owned(_)
        | Filter::OwnedByController
        | Filter::Tapped
        | Filter::EnteredThisTurn
        | Filter::CameUnderControlThisTurn
        | Filter::PutIntoGraveyardThisCombat
        | Filter::PutIntoGraveyardThisTurn { .. }
        | Filter::DiscardedByYouThisTurn
        | Filter::ExiledWithCardsNamed(_)
        | Filter::GraveArrival(_)
        | Filter::DealtDamageThisTurn
        | Filter::DealtNoncombatDamageThisTurn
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
        | Filter::DoubleFaced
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
        | Filter::OneOf(_) | Filter::CreatedWithThis
        | Filter::Chosen(_)
        | Filter::ChosenNumberIs(_)
        | Filter::Stat { .. }
        | Filter::HasWarp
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
        | Filter::ControllerControls(_)
        | Filter::GreatestOfController(..)
        | Filter::GreatestAmong(..) | Filter::ControllerHasAtMost(..)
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
        | Filter::HasDisguise
        | Filter::HasMadness
        | Filter::HasMorph | Filter::HasProtection | Filter::HasPartner
        | Filter::HasDisturb
        | Filter::HasEmbalm
        | Filter::HasEternalize
        | Filter::HasKicker
        | Filter::HasUnearth
        | Filter::HasLevelUp
        | Filter::HasModular | Filter::HasFading | Filter::HasCumulativeUpkeep | Filter::HasSuspend | Filter::CommanderKeyword(_)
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
        | Filter::InZone(_)
        | Filter::Attacking
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::AttackingPlayerOrPlaneswalkers(_)
        | Filter::AttackingAlone
        | Filter::AttackingAnotherPlayerThan(_)
        | Filter::AttackingPlayer(_)
        | Filter::ProtectedBy(_)
        | Filter::Unblocked
        | Filter::Blocking
        | Filter::Blocked => unreachable!("the table only accepts spell characteristics"),
    }
}
