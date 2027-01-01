//! What a filter says of a damage source or an exploring permanent that has left, from its
//! last-known information.
//!
//! Implements: none. Reads a filter under its callers' rules.

use vellum_card::{ChosenKind, Filter, PastFact, Players, Stat, Subtype, Types, Words};
use vellum_kernel::Number as _;
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::filter::Evaluate as _;

use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{LastKnown, ObjectRef, State};
use crate::table::GameTable;
use vellum_kernel::state::Derived;

/// [`departed_matches_x`] with an X of 0, for a filter that reads none.
#[inline]
pub(crate) fn departed_matches<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    filter: Filter,
    source: (L::Slot, &LastKnown<L>),
    you: Seat,
    words: &Words,
) -> bool {
    departed_matches_x(s, t, filter, source, you, words, 0)
}

/// Whether `filter` accepts a source that has left, in `slot` and as `row` says it last
/// existed (see [CR 608.2h]): "if it's no longer in that zone, or if the effect has moved it
/// from a public zone to a hidden zone, the effect uses the object's last known information."
/// What a row does not keep is read from the card where it is now.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
pub(crate) fn departed_matches_x<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    filter: Filter,
    source: (L::Slot, &LastKnown<L>),
    you: Seat,
    words: &Words,
    x: u32,
) -> bool {
    let (slot, row) = source;
    let known = &row.derived;
    let each = |&f: &Filter| departed_matches_x(s, t, f, source, you, words, x);
    match filter {
        Filter::All(filters) => filters.iter().all(each),
        Filter::AnyOf(filters) => filters.iter().any(each),
        Filter::Not(filter) => !each(filter),
        Filter::EnteredThisTurn => row.entered_this_turn(),
        Filter::CameUnderControlThisTurn => row.came_under_control_this_turn(),
        // A row does not keep who cast it, and no card asks this of a permanent that has left.
        Filter::CastThisTurnByYou => false,
        Filter::Token => row.is_token(),
        Filter::AttackedThisTurn => row.attacked_this_turn(),
        // The record names the source as it was when it dealt the damage.
        Filter::DealtDamageAsSourceThisTurn => s.was_damage_source(row.object()),
        Filter::EnlistedThisCombat => s.enlisted_this_combat(row.object()),
        Filter::TurnedUpThisTurn => s.turned_up_this_turn(row.object()),
        Filter::Past(PastFact::WasBlockedThisTurn) => s.was_blocked_this_turn(row.object()),
        // "It", which the caller passes as X, remembers what it was in a block with.
        Filter::InCombatWith(side, vellum_card::Objects::This) => {
            s.in_combat_with_x(row.object(), side, x)
        }
        Filter::Modified => row.was_modified(),
        // The chosen number plus one, or zero for none, is X here too. See CR 208.3: a creature
        // alone had power and toughness on the battlefield.
        Filter::ChosenNumberIs(stats) if !stats.contains(&Stat::ManaValue) => {
            matches!(ChosenValue::<L>::of_x(ChosenKind::ANY_NUMBER, x),
                Some(ChosenValue::Number(chosen)) if known.types.intersects(Types::CREATURE)
                    && stats.iter().any(|&stat| stat_of(known, stat) == Some(i64::from(chosen))))
        }
        // The caller passes the value that the ability's source chose as X. A mana value is no
        // characteristic a row keeps, so a parity or a number is read of the card.
        Filter::Chosen(kind) if kind != ChosenKind::Parity => ChosenValue::<L>::of_x(kind, x)
            .is_some_and(|value| value.is_of(t, known.types, known.colors, known.subtypes)),
        Filter::Chosen(_) | Filter::ChosenNumberIs(_) => {
            filter.matches_x(s, t, slot, you, words, x)
        }
        Filter::Whose(Players::Chosen) => {
            x.checked_sub(1) == Some(u32::from(known.controller.get()))
        }
        Filter::Whose(players) if *players == vellum_card::phrases::ACTIVE_PLAYER => {
            known.controller == s.turn().active()
        }
        Filter::Whose(players) => s.is_for(players, known.controller, you),
        Filter::OwnedByController => {
            (s.object(slot).owner()).is_none_or(|owner| owner == known.controller)
        }
        Filter::Types(types) => known.types.intersects(types),
        Filter::Supertypes(supertypes) => known.supertypes.intersects(supertypes),
        Filter::SubtypeWord(word) => known.subtypes.contains(t.subtypes(), word.read(words)),
        Filter::Keywords(keywords) => known.keywords.matches(keywords),
        Filter::WithToxic => s.had_toxic(t, row),
        Filter::ColorWords(colors) => known.colors.intersects(colors.read(words)),
        Filter::Colorless => known.colors.is_empty(),
        Filter::Colored => !known.colors.is_empty(),
        Filter::ColorNotedInDraft(card) => known.colors.intersects(t.draft_notes(you, card).colors),
        Filter::CreatureTypeNotedInDraft(card) => t.noted_draft_type(you, card, known.subtypes),
        Filter::CreatureTypeCountAtLeast(n) => known.subtypes.has_creature_types(t.subtypes(), n),
        Filter::Multicolored => known.colors.is_multicolored(),
        Filter::ColorCount(n) => known.colors.0.count_ones() == u32::from(n),
        // The card may have another name than the permanent had, as one that was a copy has.
        Filter::Named(name) => row.names(t).include(name),
        Filter::NameNotedInDraft(card) => {
            let names = row.names(t);
            (t.draft_notes(you, card).names.iter()).any(|name| names.include(name))
        }
        Filter::NameFirstPrintedIn(set) => {
            let names = row.names(t);
            set.names.iter().any(|name| names.include(name))
        }
        Filter::Historic => Filter::is_historic(known.types, known.supertypes, || {
            known.subtypes.contains(t.subtypes(), Subtype::Saga)
        }),
        Filter::Any
        | Filter::Owned(_)
        | Filter::Tapped
        | Filter::AttackedThisCombat
        | Filter::ActivatedThisTurn
        | Filter::CouldHaveAttackedThisTurn
        | Filter::Past(_)
        | Filter::BlockedThisTurn
        | Filter::AttackedOrBlockedSinceYourLastUpkeep
        | Filter::DealtDamageThisTurn
        | Filter::DealtNoncombatDamageThisTurn
        | Filter::WasCast
        | Filter::RepresentedByCard
        | Filter::PaidWithManaFrom(_)
        | Filter::SpellCastOrdinalThisTurn(_)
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
        | Filter::HasDealtDamage
        | Filter::HasDealtCombatDamage
        | Filter::WithCounter(_)
        | Filter::CountersAtLeast(..)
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
        | Filter::OneOf(_)
        | Filter::CreatedWithThis
        | Filter::AttachedTo(_)
        | Filter::AttachedToPlayer(_)
        | Filter::InCombatWith(..)
        | Filter::AttackingSameAs(_)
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
        | Filter::Stat { .. }
        | Filter::ManaCostIs(_)
        | Filter::ManaCostHasX
        | Filter::ManaCostHasColor(_)
        | Filter::HasPhyrexianMana
        | Filter::InZone(_)
        | Filter::Attacking
        | Filter::AttackingYouOrYourPlaneswalkers
        | Filter::AttackingPlayerOrPlaneswalkers(_)
        | Filter::AttackingAlone
        | Filter::AttackingAnotherPlayerThan(_)
        | Filter::AttackingPlayer(_)
        | Filter::ProtectedBy(_)
        | Filter::Unblocked
        | Filter::Goaded
        | Filter::Renowned
        | Filter::Stickered(_)
        | Filter::Suspected
        | Filter::Prepared
        | Filter::Unpaired
        | Filter::RingBearer(_)
        | Filter::FaceDown
        | Filter::Transformed
        | Filter::Nameless
        | Filter::Saddled
        | Filter::CrewedByThisThisTurn
        | Filter::BandedWithThis
        | Filter::CrewedOrSaddledThisThisTurn
        | Filter::CrewedThisThisTurn
        | Filter::DealtDamageByThisThisTurn
        | Filter::PutIntoGraveyardThisCombat
        | Filter::PutIntoGraveyardThisTurn { .. }
        | Filter::DiscardedByYouThisTurn
        | Filter::ExiledWithCardsNamed(_)
        | Filter::GraveArrival(_)
        | Filter::Blocking
        | Filter::Blocked
        | Filter::Targets { .. }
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
        | Filter::HasWarp
        | Filter::HasForetell
        | Filter::WasKicked
        | Filter::Warped
        | Filter::Foretold
        | Filter::Suspended
        | Filter::Equipped
        | Filter::EquippedWith(_)
        | Filter::Enchanted { .. }
        | Filter::EnchantedByYou
        | Filter::SharesColorWithThis
        | Filter::EnchantedByAnother
        | Filter::SharesCreatureTypeWithThis
        | Filter::HasActivatedAbility
        | Filter::HasNonManaActivatedAbility
        | Filter::HasTapAbility
        | Filter::HasRampage
        | Filter::HasManaAbility
        | Filter::CouldProduceColorless
        | Filter::NoAbilities => filter.matches(s, t, slot, you, words),
    }
}

/// The power, the toughness or their sum that a permanent had as `known` says it last was. A row
/// keeps no mana value and no base power.
fn stat_of<L: Layout>(known: &Derived<L>, stat: Stat) -> Option<i64> {
    let (power, toughness) = (known.power.to_i64(), known.toughness.to_i64());
    match stat {
        Stat::Power => Some(power),
        Stat::Toughness => Some(toughness),
        Stat::PowerPlusToughness => Some(power.saturating_add(toughness)),
        Stat::PowerParity => Some(power.rem_euclid(2)),
        Stat::ManaValue | Stat::BasePower | Stat::BaseToughness => None,
    }
}

/// Whether `filter`, read for `you`, accepts the permanent `explorer`, which explores or connives
/// (see CR 701.50b) under the control of `player` (see [CR 701.44c]): "If a permanent is no longer on the battlefield as an
/// effect instructs it to explore, its last known information is used to determine which object
/// explored and who controlled it." A permanent that left with no row kept, as one does that left before a reflexive or delayed
/// ability was made to have it explore, is taken to have been
/// a creature that `player` controlled, as what an effect has explore is one, and the rest of
/// what it was is read from its card where that is now.
///
/// [CR 701.44c]: https://yawgatog.com/resources/magic-rules/#R70144c
#[cold]
#[inline(never)]
pub(crate) fn explorer_matches<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    filter: Filter,
    (explorer, player): (ObjectRef<L>, Seat),
    you: Seat,
    words: &Words,
) -> bool {
    if s.is_current(explorer) {
        return filter.matches(s, t, explorer.slot, you, words);
    }
    if let Some(row) = s.last_known(explorer) {
        return departed_matches(s, t, filter, (explorer.slot, row), you, words);
    }
    let each = |&f: &Filter| explorer_matches(s, t, f, (explorer, player), you, words);
    if let Filter::All(filters) = filter {
        filters.iter().all(each)
    } else if let Filter::AnyOf(filters) = filter {
        filters.iter().any(each)
    } else if let Filter::Not(filter) = filter {
        !each(filter)
    } else if let Filter::Whose(players) = filter {
        s.is_for(players, player, you)
    } else if let Filter::Types(types) = filter {
        types.intersects(Types::CREATURE)
    } else {
        filter.matches(s, t, explorer.slot, you, words)
    }
}
