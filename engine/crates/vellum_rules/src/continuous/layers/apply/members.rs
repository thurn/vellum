//! Which permanents a static ability's continuous effect applies to as its layer applies,
//! and whether its "as long as" holds, read against the layer results so far.
//!
//! Implements: none. Finds the members for the layer effects in the parent module.

use vellum_kernel::derive::Rederive;
use vellum_kernel::filter::Evaluate as _;
use vellum_kernel::memos::LinkKind;
use vellum_kernel::static_ability::{self, GraveyardScope, LayerResults, NamedPlayer, NoResults};

use vellum_card::Words;

use super::Reader;
use super::filtering::{self, passes};
use crate::bitboard::Bitboard;
use crate::card::Objects;
use crate::filter::Filter;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::Derived;
use crate::table::GameTable;

/// The permanent in `slot` and the creature it is paired with, if any.
fn pair<L: Layout>(s: &Rederive<'_, L>, slot: L::Slot) -> Bitboard<L::Slot> {
    let mut pair = Bitboard::single(slot);
    if let Some(other) = s.paired_with_in(slot, s.rows()) {
        pair.insert(other);
    }
    pair
}

/// The permanents `ability`, a static ability of the permanent at battlefield position `at`,
/// applies to now, or none if its "as long as" does not hold. Both
/// are read against the layer results so far ([CR 611.3a]): "A continuous effect generated
/// by a static ability isn't 'locked in'; it applies at any given moment to whatever its
/// text indicates." So "creatures you control" are the permanents that are creatures and
/// controlled by the ability's controller after layers 2 to 6 have applied, when the effect
/// applies in layer 7c ([CR 613.1]): "all applicable continuous effects are applied in a
/// series of layers".
///
/// "You" is the controller of the permanent with the ability as the layers so far left it
/// (see [CR 109.5]): "For a static ability, this is the current controller of the object it's
/// on."
///
/// [CR 611.3a]: https://yawgatog.com/resources/magic-rules/#R6113a
/// [CR 613.1]: https://yawgatog.com/resources/magic-rules/#R6131
/// [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095
#[allow(clippy::too_many_lines, reason = "one arm per kind of objects")]
pub(in crate::continuous::layers) fn static_members<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    at: usize,
    ability: &'static vellum_card::Ability,
    words: Words,
) -> Bitboard<L::Slot> {
    let slot = s.battlefield()[at];
    let Some(spec) = ability.layer() else {
        unreachable!("the recompute lists the static abilities that have a layer effect");
    };
    let so_far = SoFar {
        s,
        t,
        at,
        by: Reader {
            you: s.rows()[at].controller,
            words,
            at: Some(at),
            emblem: None,
        },
    };
    if spec
        .condition
        .as_ref()
        .is_some_and(|condition| !static_ability::holds(s, at, condition, &so_far))
    {
        return Bitboard::EMPTY;
    }
    let members = match spec.affected {
        Objects::This => Bitboard::single(slot),
        Objects::AttachedTo => s
            .object(slot)
            .attached_to()
            .filter(|&a| s.battlefield_position(a).is_some())
            .map_or(Bitboard::EMPTY, Bitboard::single),
        // Soulbond's "each of those creatures": this permanent and the creature it is paired
        // with, read against the layer results so far (see CR 702.95e).
        Objects::Pair => pair(s, slot),
        // The creature it chose as it entered, whoever controls that now (see CR 607.2d).
        Objects::ChosenPermanent => {
            s.linked(LinkKind::ChosenAsEntered, s.object_ref(slot)) & s.permanents().slots()
        }
        Objects::All { filter, .. } | Objects::Everywhere(filter) => so_far.select(filter),
        // "Each other": never the permanent with the ability, whatever it has become.
        Objects::Other(&Objects::All { filter, .. }) => {
            let mut members = so_far.select(filter);
            members.remove(slot);
            members
        }
        Objects::Other(_)
        | Objects::Target(_)
        | Objects::Those
        | Objects::VoteLeaders
        | Objects::Each
        | Objects::LastOfThose
        | Objects::GotCounters
        | Objects::LookedAt
        | Objects::Sacrificed
        | Objects::DestroyedBySpell
        | Objects::CounteredSources
        | Objects::SourcesToCounter
        | Objects::Tapped
        | Objects::Milled
        | Objects::Discarded
        | Objects::DiscardedBy(_)
        | Objects::MovedForPlayer(_)
        | Objects::ExiledThisWay
        | Objects::ExiledForThisCost
        | Objects::CreatedThisWay
        | Objects::PutIntoGraveyardThisWay
        | Objects::TriggeredOn
        | Objects::TriggeredOnIn(_)
        | Objects::TriggeringSpellTarget
        | Objects::TriggeredDealer
        | Objects::ThisIn(_)
        | Objects::Granter
        | Objects::Creator
        | Objects::AttachedToOf(_)
        | Objects::Carried
        | Objects::CarriedPart(_)
        | Objects::CarriedYouControl
        | Objects::ExiledWithThis
        | Objects::LastExiledCreatureWithThis
        | Objects::LibraryTop { .. }
        | Objects::LibraryBottom { .. }
        | Objects::AllButLibraryBottom { .. }
        | Objects::TopOfYourGraveyard(_)
        | Objects::GraveyardTop { .. }
        | Objects::GraveyardBottom(_)
        | Objects::Matching(..)
        | Objects::And(..)
        | Objects::ExceptThose(_)
        | Objects::BandedWith(_)
        | Objects::BlockedEarlierBy(_)
        | Objects::BlockedThisTurnBy(_)
        | Objects::BlockedOrWasBlockedByThisTurn(_)
        | Objects::ExceptThoseOf(..)
        | Objects::PutOntoBattlefieldWithThis
        | Objects::AssimilatedWithThis
        | Objects::DiedThisTurnDamagedByThis
        | Objects::NotedByThisStill(_)
        | Objects::Convoked
        | Objects::WasAttachedToThis(_)
        | Objects::WasAttachedToTarget(..)
        | Objects::HostOfTarget(_)
        | Objects::OtherExiledWithThis
        | Objects::RevealedBy(_)
        | Objects::RevealedAsNamed
        | Objects::DrawnThisTurn(_)
        | Objects::InZoneOf { .. }
        | Objects::CardsIn { .. }
        | Objects::Paid(_) => {
            unreachable!("the card table refuses a static ability on any other set")
        }
    };
    if !members.is_empty() {
        crate::coverage::hit(ability);
    }
    members
}

/// The permanents `ability`, a static ability of an emblem or of a card in a graveyard, applies to
/// now, with `you` the emblem's holder or the player whose graveyard it is: those its filter
/// accepts while its "as long as" holds, read against the layer results so far as
/// [`static_members`] reads them. The card table accepts such an ability only with a filter over
/// the battlefield, or over cards in a graveyard for an emblem that gives them retrace, with no "as long as" for an emblem
/// (`vellum_kernel::static_ability::check_emblem`), and for a card one that asks nothing about the
/// ability's own object (`vellum_kernel::elsewhere`), which is no permanent.
pub(in crate::continuous::layers) fn members_for_player<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    you: Seat,
    emblem: Option<u8>,
    words: Words,
    ability: &'static vellum_card::Ability,
) -> Bitboard<L::Slot> {
    // The place of the ability's permanent, which it has none of and nothing here reads.
    const NOWHERE: usize = usize::MAX;
    let Some(vellum_card::LayerSpec {
        affected: Objects::All { filter, .. } | Objects::Everywhere(filter),
        condition,
        ..
    }) = ability.layer()
    else {
        unreachable!("the card table refuses such a static ability on any other set");
    };
    let so_far = SoFar {
        s,
        t,
        at: NOWHERE,
        by: Reader {
            you,
            words,
            at: None,
            emblem,
        },
    };
    if (condition.as_ref()).is_some_and(|c| !static_ability::holds(s, NOWHERE, c, &so_far)) {
        return Bitboard::EMPTY;
    }
    let members = so_far.select(*filter);
    if !members.is_empty() {
        crate::coverage::hit(ability);
    }
    members
}

/// Whether `condition`, of an ability of an emblem of `you` that changes a rule, holds now:
/// "As long as you control a Gideon planeswalker". An emblem is no permanent, so only what
/// `you` control answers it.
#[cold]
#[inline(never)]
pub(in crate::continuous::layers) fn holds_for_player<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    you: Seat,
    condition: &vellum_card::Condition,
) -> bool {
    // The place of the ability's permanent, which it has none of and nothing here reads.
    const NOWHERE: usize = usize::MAX;
    let results = SoFar {
        s,
        t,
        at: NOWHERE,
        by: Reader {
            you,
            words: Words::NONE,
            at: None,
            emblem: None,
        },
    };
    static_ability::holds(s, NOWHERE, condition, &results)
}

/// Whether a static ability's "as long as" holds, for one that reads only what the layers
/// start from ([`static_ability::reads_results`] says no): the same before and after they
/// run, so read as the recompute lists the ability.
pub(in crate::continuous::layers) fn holds_from_base<L: Layout>(
    s: &Rederive<'_, L>,
    at: usize,
    condition: &vellum_card::Condition,
) -> bool {
    static_ability::holds(s, at, condition, &NoResults)
}

/// Whether the condition of a player rule holds after all layers have applied (see CR 613.11).
#[cold]
#[inline(never)]
pub(in crate::continuous::layers) fn holds_after_layers<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    at: usize,
    condition: &vellum_card::Condition,
) -> bool {
    let results = SoFar {
        s,
        t,
        at,
        by: Reader {
            you: s.rows()[at].controller,
            words: s.words_of(s.battlefield()[at]),
            at: Some(at),
            emblem: None,
        },
    };
    static_ability::holds(s, at, condition, &results)
}

/// The slot of the permanent or emblem whose static ability `by` is reading.
pub(super) fn source_slot<L: Layout>(s: &Rederive<'_, L>, by: Reader) -> Option<L::Slot> {
    if let Some(at) = by.at {
        Some(s.battlefield()[at])
    } else {
        by.emblem
            .and_then(|at| s.emblem_object(by.you, usize::from(at)))
            .map(|object| object.slot)
    }
}

/// The layer results so far, read for the static ability of the permanent at position `at`
/// by `by`.
struct SoFar<'r, 'a, L: Layout> {
    s: &'r Rederive<'a, L>,
    t: &'r GameTable,
    at: usize,
    by: Reader,
}

impl<L: Layout> SoFar<'_, '_, L> {
    fn passes_at(&self, filter: Filter, i: usize) -> bool {
        passes(self.s, self.t, filter, i, self.by)
    }

    /// The permanents that pass `filter`. Resolve a subtype word once for the whole
    /// battlefield so each permanent only tests its subtype bits.
    #[allow(clippy::too_many_lines, reason = "one arm per filter")]
    fn select(&self, filter: Filter) -> Bitboard<L::Slot> {
        match filter {
            Filter::SubtypeWord(word) => {
                let has = self.t.subtypes().has(word.read(&self.by.words));
                self.select_rows(|row| has.of(row.subtypes))
            }
            Filter::Types(types) => self.select_rows(|row| row.types.intersects(types)),
            Filter::Supertypes(supertypes) => {
                self.select_rows(|row| row.supertypes.intersects(supertypes))
            }
            // "Nonbasic" and "noncreature" read one row each, as [`passes`] does.
            Filter::Not(&Filter::Supertypes(supertypes)) => {
                self.select_rows(|row| !row.supertypes.intersects(supertypes))
            }
            Filter::Not(&Filter::Types(types)) => {
                self.select_rows(|row| !row.types.intersects(types))
            }
            Filter::All(
                [Filter::Types(types), Filter::SubtypeWord(word)]
                | [Filter::SubtypeWord(word), Filter::Types(types)],
            ) => {
                let has = self.t.subtypes().has(word.read(&self.by.words));
                self.select_rows(|row| row.types.intersects(*types) && has.of(row.subtypes))
            }
            Filter::All(filters) => match filters.split_first() {
                Some((&first, rest)) => rest.iter().fold(self.select(first), |members, &f| {
                    if members.is_empty() {
                        members
                    } else {
                        members & self.select(f)
                    }
                }),
                None => self.select_rows(|_| true),
            },
            Filter::Any
            | Filter::Keywords(_)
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
            | Filter::Stat { .. }
            | Filter::ManaCostIs(_)
            | Filter::HasWarp
            | Filter::HasForetell
            | Filter::WasKicked
            | Filter::Warped
            | Filter::Foretold
            | Filter::Suspended
            | Filter::ManaCostHasX
            | Filter::ManaCostHasColor(_)
            | Filter::HasPhyrexianMana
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
            | Filter::Historic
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
            | Filter::Chosen(_)
            | Filter::ChosenNumberIs(_)
            | Filter::Not(_)
            | Filter::AnyOf(_)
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
            | Filter::Blocked => self.select_each(filter),
        }
    }

    /// Whose graveyards `scope` names, and for which player: the controller, as layer 2 left it, of
    /// the permanent with the ability or of the one that it is attached to, or the player chosen.
    fn graveyards(&self, scope: GraveyardScope) -> (GraveyardScope, Option<Seat>) {
        match scope {
            GraveyardScope::AttachedController => {
                (GraveyardScope::Controller, self.hosts_controller())
            }
            GraveyardScope::Chosen => (
                GraveyardScope::Controller,
                super::filtering::chosen_by(self.s, self.by),
            ),
            GraveyardScope::All | GraveyardScope::Controller | GraveyardScope::Opponents => {
                (scope, Some(self.by.you))
            }
        }
    }

    /// The controller, as layer 2 left it, of what the permanent with the ability is attached to.
    fn hosts_controller(&self) -> Option<Seat> {
        let host = (self.s.object(self.s.battlefield()[self.at]).attached_to())
            .and_then(|host| self.s.battlefield_position(host));
        host.map(|at| self.s.rows()[at].controller)
    }

    /// [`SoFar::select`] by asking the filter of each permanent in turn.
    fn select_each(&self, filter: Filter) -> Bitboard<L::Slot> {
        (self.s.battlefield().iter().copied().enumerate())
            .filter_map(|(i, slot)| self.passes_at(filter, i).then_some(slot))
            .collect()
    }

    fn select_rows(&self, matches: impl Fn(&Derived<L>) -> bool) -> Bitboard<L::Slot> {
        self.s
            .battlefield()
            .iter()
            .copied()
            .zip(self.s.rows())
            .filter_map(|(slot, row)| matches(row).then_some(slot))
            .collect()
    }
}

impl<L: Layout> LayerResults for SoFar<'_, '_, L> {
    fn is(&self, filter: Filter) -> bool {
        self.passes_at(filter, self.at)
    }

    fn host_is(&self, filter: Filter) -> bool {
        let slot = self.s.battlefield()[self.at];
        (self.s.object(slot).attached_to())
            .and_then(|host| self.s.battlefield_position(host))
            .is_some_and(|host| self.passes_at(filter, host))
    }

    #[cold]
    fn count_controlled_by(&self, whose: NamedPlayer, filter: Filter) -> usize {
        let player = match whose {
            NamedPlayer::HostsController => self.hosts_controller(),
            NamedPlayer::Chosen => self.s.chosen_player(self.s.battlefield()[self.at]),
        };
        let Some(player) = player else {
            return 0;
        };
        (self.s.battlefield().iter().zip(self.s.rows()).enumerate())
            .filter(|&(i, (_, row))| row.controller == player && self.passes_at(filter, i))
            .map(|(_, (&slot, _))| usize::try_from(self.s.multiplicity(slot)).unwrap_or(usize::MAX))
            .fold(0, usize::saturating_add)
    }

    #[cold]
    fn most_opposing_count(&self, filter: Filter) -> usize {
        (self.s.opponents_of(self.by.you).in_seat_order())
            .map(|you| {
                let by = Reader { you, ..self.by };
                filtering::count_permanents(self.s, self.t, filter, false, by)
            })
            .max()
            .unwrap_or(0)
    }

    fn tally(&self, players: crate::card::Players, tally: crate::card::Tally) -> i64 {
        let span = crate::card::Span::ThisTurn;
        self.s.tally_for(self.t, self.by.you, players, tally, span)
    }

    fn tally_happened(&self, players: crate::card::Players, tally: crate::card::Tally) -> bool {
        let span = crate::card::Span::ThisTurn;
        (self.s).tally_happened_for(self.t, self.by.you, players, tally, span)
    }

    fn cast_spell_kind(&self, players: crate::card::Players, filter: &Filter) -> bool {
        (self.s).cast_spell_kind_for(self.t, self.by.you, players, filter)
    }

    #[cold]
    fn attacked_with_at_least(
        &self,
        players: vellum_card::Players,
        filter: &'static Filter,
        least: u8,
    ) -> bool {
        (self.s).attacked_with_at_least_for(self.t, self.by.you, players, filter, least)
    }

    #[cold]
    fn put_counter_on_kind(&self, players: vellum_card::Players, filter: &Filter) -> bool {
        (self.s).put_counter_on_kind_for(self.t, self.by.you, players, filter)
    }

    #[cold]
    fn entered_under(&self, players: vellum_card::Players, filter: &Filter, another: bool) -> bool {
        let slot = self.s.battlefield()[self.at];
        let named = if players == vellum_card::Players::You {
            crate::PlayerSet::only(self.by.you)
        } else {
            debug_assert_eq!(
                players,
                vellum_card::Players::EachOpponent,
                "the card table refuses another player in this condition"
            );
            self.s.opponents_of(self.by.you)
        };
        let span = vellum_card::Span::ThisTurn;
        (self.s.with_departed_actors(players, named).in_seat_order()).any(|player| {
            let (once, again) = self.s.entry_kind(self.t, span, filter, player);
            if !another {
                return once;
            }
            again || once && !self.s.first_to_enter(self.t, slot, span, player, filter)
        })
    }

    fn chosen_color_most_common(&self) -> bool {
        filtering::chosen_color_most_common(self.s, self.at)
    }

    fn most_common_colors(&self) -> vellum_card::Colors {
        filtering::most_common_colors(self.s)
    }

    fn own_hand(&self) -> u32 {
        self.s.hand_size(self.by.you)
    }

    fn unlocked_doors(&self, filter: Filter) -> usize {
        let doors = self.s.unlocked_doors(self.t, self.select(filter));
        usize::try_from(doors).unwrap_or(usize::MAX)
    }

    fn you(&self) -> Seat {
        self.by.you
    }

    #[cold]
    fn library_top_is(&self, filter: Filter) -> bool {
        let you = self.by.you;
        (self.s.library_cards_from_top(you).next()).is_some_and(|top| {
            !self.s.object(top).is_token()
                && filter.matches(self.s, self.t, top, you, &self.by.words)
        })
    }

    fn starting_life(&self) -> i64 {
        i64::from(self.t.format().starting_life())
    }

    fn graveyard_cards(&self, scope: GraveyardScope, filter: Filter) -> usize {
        let (scope, you) = self.graveyards(scope);
        (self.s).graveyard_cards_passing(self.t, scope, you, filter, &self.by.words)
    }

    #[cold]
    fn most_opposing_graveyard_cards(&self, filter: Filter) -> usize {
        (self.s.opponents_of(self.by.you).in_seat_order())
            .map(|opp| {
                self.s.graveyard_cards_passing(
                    self.t,
                    GraveyardScope::Controller,
                    Some(opp),
                    filter,
                    &self.by.words,
                )
            })
            .max()
            .unwrap_or(0)
    }

    fn exiled_cards(&self, owners: vellum_card::Players, quality: Filter) -> usize {
        (self.s).exiled_cards_of(self.t, self.by.you, owners, quality, &self.by.words)
    }

    fn graveyard_types(&self, scope: GraveyardScope) -> usize {
        let (scope, player) = self.graveyards(scope);
        self.s.card_types_in_graveyard_scope(self.t, scope, player)
    }

    fn graveyard_mana_values(&self, scope: GraveyardScope) -> usize {
        let (scope, player) = self.graveyards(scope);
        (self.s).mana_values_in_graveyard_scope(self.t, scope, player)
    }

    fn exiled_card_types(&self) -> u32 {
        let source = self.s.object_ref(self.s.battlefield()[self.at]);
        self.s.exiled_card_types(self.t, source)
    }

    fn exiled_with_count(&self, cards: vellum_kernel::query::ExiledCards) -> u32 {
        let source = self.s.object_ref(self.s.battlefield()[self.at]);
        self.s.exiled_with_count(self.t, source, cards)
    }

    fn any(&self, filter: Filter) -> bool {
        filtering::any(self.s, self.t, filter, self.by)
    }

    fn different_powers(&self, filter: Filter) -> usize {
        let rows = self.s.rows();
        let at = |slot| self.s.battlefield_position(slot).expect("a permanent");
        crate::interpret::distinct::different_values::<L, _>(self.select(filter), |slot| {
            rows[at(slot)].power
        })
    }

    fn counter_kinds(&self, filter: Filter) -> usize {
        crate::interpret::distinct::kinds_of_counters(self.s, self.select(filter))
    }

    fn counters_on(&self, filter: Filter, kind: vellum_card::CounterKind) -> usize {
        let battlefield = self.s.battlefield();
        (0..battlefield.len())
            .filter(|&i| self.passes_at(filter, i))
            .map(|i| self.s.counters_on_each(battlefield[i], kind))
            .fold(0, usize::saturating_add)
    }

    fn counters_among(&self, filter: Filter) -> usize {
        let battlefield = self.s.battlefield();
        (0..battlefield.len())
            .filter(|&i| self.passes_at(filter, i))
            .map(|i| self.s.all_counters_on_each(battlefield[i]))
            .fold(0, usize::saturating_add)
    }

    fn devotion(&self, colors: crate::card::Colors) -> u32 {
        let colors = self.by.words.colors_of(colors);
        let devotion = super::filtering::devotion(self.s, self.t, colors, self.by.you);
        u32::try_from(devotion).unwrap_or(u32::MAX)
    }

    fn count(&self, filter: Filter) -> usize {
        if !self.s.has_stacks() {
            return (0..self.s.battlefield().len())
                .filter(|&i| self.passes_at(filter, i))
                .count();
        }
        let battlefield = self.s.battlefield();
        (0..battlefield.len())
            .filter(|&i| self.passes_at(filter, i))
            .fold(0usize, |acc, i| {
                let mult =
                    usize::try_from(self.s.multiplicity(battlefield[i])).unwrap_or(usize::MAX);
                acc.saturating_add(mult)
            })
    }
}
