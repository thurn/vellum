//! The objects that qualify for parts of casting and activation costs.
//!
//! Implements: none. Reads cost filters for the rules declared by the parent module.

use vellum_kernel::Number as _;

use crate::bitboard::Bitboard;
use crate::card::{
    Chosen, Cost, CostAction, CostPart, Face, Filter, Measure, Objects, Purpose, Words,
};
use crate::continuous::rule_change::{cant_be_sacrificed, crew_power};
use crate::filter::{Evaluate, same_name};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::CounterKind;
use crate::state::{State, Zone, ZoneKey};
use crate::table::GameTable;
use crate::zones::counters::any;

use super::among::Taken;
use super::materials::Kinds;

/// The objects `player` may pay a part with: of those in the part's zone that are the
/// player's, the ones its filter accepts, without `itself`, the object the cost is on, where
/// the part says "other". A spell is never among them: its caster moves it to the stack
/// before paying (CR 601.2a), so it can't pay for itself.
///
/// On the battlefield they are permanents the player controls, and untapped ones for a part
/// that taps them, tapped ones for a part that untaps them, or ones with a counter the part may take for a part that removes it ([CR 118.3](https://yawgatog.com/resources/magic-rules/#R1183): "a
/// permanent that's already tapped can't be tapped to pay a cost"). Summoning sickness doesn't
/// stop them: tapping them is a cost of this ability, not an ability of theirs with {T}
/// (see CR 302.6). Elsewhere they are cards
/// (see [CR 111.6](https://yawgatog.com/resources/magic-rules/#R1116): "A token isn't a card"): a
/// sacrificed token remains in a graveyard until state-based actions are checked.
pub(crate) fn candidates<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    itself: L::Slot,
    action: CostAction,
    chosen: &Chosen,
) -> Bitboard<L::Slot> {
    candidates_through(
        s,
        t,
        player,
        itself,
        action,
        chosen,
        s.words_as_spell(itself),
    )
}

/// [`candidates`] for a part of the cost of casting `face`, the card in `spell`, which may not be
/// on the stack yet. A part that asks for a color of the spell reads the face being cast (see CR
/// 709.3b). Until the card is on the stack its own colors are those of its front face, or of both
/// halves of a split card, so a card with several faces is read from `face` instead.
pub(in crate::casting) fn candidates_casting<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    spell: L::Slot,
    face: &Face,
    action: CostAction,
    chosen: &Chosen,
) -> Bitboard<L::Slot> {
    if chosen.zone != Zone::Hand
        || !chosen.filter.reads_this_colors()
        || s.object(spell).zone() == Zone::Stack
        || t.def(s.card_really_is(spell)).face_ixs().count() == 1
    {
        return candidates(s, t, player, spell, action, chosen);
    }
    let words = s.words_as_spell(spell);
    let x = u32::from(face.defined_colors().0);
    let mut cards = s.zone(ZoneKey::Of(player, chosen.zone));
    cards.remove(spell);
    cards.filter(|slot| {
        s.card_behind(slot).is_some()
            && accepts_card(s, t, &chosen.filter, slot, (player, &words, x))
    })
}

impl<L: Layout> super::moving::Payment<'_, L> {
    /// The objects that may pay the part `chosen` of this spell's cost.
    pub(super) fn candidates(
        &self,
        s: &State<L>,
        action: CostAction,
        chosen: &Chosen,
    ) -> Bitboard<L::Slot> {
        candidates_casting(
            s,
            self.t,
            self.player,
            self.spell,
            self.face,
            action,
            chosen,
        )
    }
}

/// The candidates for a cost read through its ability's word map.
pub(crate) fn candidates_through<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    itself: L::Slot,
    action: CostAction,
    chosen: &Chosen,
    words: Words,
) -> Bitboard<L::Slot> {
    eligible::<L, true>(s, t, player, itself, action, chosen, words)
}

/// An entry cost or a special action is neither casting nor activation (see CR 116.1).
pub(crate) fn outside_casting<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    itself: L::Slot,
    action: CostAction,
    chosen: &Chosen,
) -> Bitboard<L::Slot> {
    eligible::<L, false>(s, t, player, itself, action, chosen, s.words_of(itself))
}

/// Whether `filter` accepts `itself`, the object a cost is on, only as something other than itself:
/// "another creature or an artifact" says "another" of the creature alone, so an artifact creature
/// may pay its own cost. A filter outside a resolution can't read [`vellum_card::Objects::This`]
/// for itself.
#[cold]
#[inline(never)]
fn leaves_out<L: Layout>(
    filter: &Filter,
    s: &State<L>,
    t: &GameTable,
    itself: L::Slot,
    player: Seat,
) -> bool {
    let words = s.words_of(itself);
    if let Filter::AnyOf(parts) = filter
        && parts.iter().any(Filter::is_another)
    {
        return !(parts.iter())
            .any(|part| !part.is_another() && part.matches(s, t, itself, player, &words));
    }
    filter.is_another()
}

/// Whether `player` can't sacrifice the permanent in `slot` for the part `chosen` of a cost of
/// `itself`, that of a spell or activated ability or of a special action. Without
/// `CAST_OR_ACTIVATE` only what keeps it from being sacrificed at all stops it.
fn cant_sacrifice<L: Layout, const CAST_OR_ACTIVATE: bool>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    itself: L::Slot,
    chosen: &Chosen,
    slot: L::Slot,
) -> bool {
    if !CAST_OR_ACTIVATE {
        return cant_be_sacrificed(s, t, slot);
    }
    crate::continuous::rule_change::cant_sacrifice_to_pay(s, t, player, slot)
        && (cant_be_sacrificed(s, t, slot) || !of_special_action(s, t, itself, chosen))
}

/// Whether `chosen` is what a special action of the permanent in `itself` costs
/// ([`vellum_card::Ability::sacrifice_to_ignore`]). The machine that pays for activations pays it,
/// but what stops a sacrifice "to cast spells or activate abilities" doesn't stop it, since it is
/// neither (see CR 116.1). An activated ability of the same permanent with the same cost is still
/// stopped, and then so is this, since the cost alone doesn't say which is paid for. Asked only of a permanent that such a rule protects.
#[cold]
#[inline(never)]
fn of_special_action<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    itself: L::Slot,
    chosen: &Chosen,
) -> bool {
    let costs_it = |special: bool| {
        s.abilities(t, itself).any(|(_, ability)| {
            ability.is_special_action_of_a_permanent() == special
                && (ability.cost().parts().iter())
                    .any(|part| matches!(part, CostPart::Chosen(_, of) if of == chosen))
        })
    };
    s.object(itself).on_battlefield() && costs_it(true) && !costs_it(false)
}

fn eligible<L: Layout, const CAST_OR_ACTIVATE: bool>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    itself: L::Slot,
    action: CostAction,
    chosen: &Chosen,
    words: Words,
) -> Bitboard<L::Slot> {
    let (x, host_only) = (this_colors(s, t, itself, chosen), chosen.is_host());
    match chosen.zone {
        Zone::Battlefield if let CostAction::BeamUp { not_granter } = action => {
            let returned = eligible::<L, CAST_OR_ACTIVATE>(
                s,
                t,
                player,
                itself,
                CostAction::ReturnToHand,
                chosen,
                words,
            );
            super::beam_up::able(s, t, itself, not_granter, returned)
        }
        Zone::Battlefield => s
            .battlefield()
            .iter()
            .copied()
            .filter(|&slot| {
                (slot != itself || !chosen.other && !leaves_out(&chosen.filter, s, t, itself, player))
                    && s.controller(slot) == player
                    && if host_only {
                        s.object(itself).attached_to() == Some(slot)
                    } else {
                        chosen.filter.matches_x(s, t, slot, player, &words, x)
                    }
                    && !(action == CostAction::Tap && s.object(slot).is_tapped())
                    && (action != CostAction::Untap || can_untap_to_pay(s, t, slot))
                    && !(action == CostAction::Sacrifice
                        && cant_sacrifice::<L, CAST_OR_ACTIVATE>(s, t, player, itself, chosen, slot))
                    // Any permanent takes no counters, as blight X with an X of 0 asks.
                    && !matches!(action, CostAction::PutCounters(kind, 1..)
                        if crate::continuous::rule_change::permanent_cant_get_counters(s, t, slot, kind))
                    && super::among::removes(action)
                        .is_none_or(|taken| any::removable(s, t, slot, taken.kind) > 0)
            })
            .collect(),
        // The command zone keeps its own set, not one for each owner.
        Zone::Command => (s.in_zone(Zone::Command) & s.commanders_of(player)).filter(|slot| {
            slot != itself && chosen.filter.matches_x(s, t, slot, player, &words, x)
        }),
        Zone::Exile if action == CostAction::Process => {
            super::process::candidates(s, player, Some(itself))
                .filter(|slot| chosen.filter.matches_x(s, t, slot, player, &words, x))
        }
        // "A card exiled with this creature", whoever owns it (see CR 607.2a).
        Zone::Exile if action == CostAction::PutExiledWithThis => {
            super::process::exiled_with(s, t, itself)
                .filter(|slot| chosen.filter.matches_x(s, t, slot, player, &words, x))
        }
        Zone::Graveyard if action.takes_from_any_graveyard() => {
            let mut cards = s.in_zone(Zone::Graveyard);
            cards.remove(itself);
            cards.filter(|slot| {
                s.card_behind(slot).is_some()
                    && chosen.filter.matches_x(s, t, slot, player, &words, x)
            })
        }
        // "A permanent you control or suspended card you own".
        Zone::Exile if let Some(Taken { kind, .. }) = super::among::removes(action) => {
            let permanents = Chosen {
                zone: Zone::Battlefield,
                ..*chosen
            };
            let permanents = eligible::<L, CAST_OR_ACTIVATE>(
                s,
                t,
                player,
                itself,
                action,
                &permanents,
                words,
            );
            permanents
                | s.zone(ZoneKey::Of(player, Zone::Exile)).filter(|slot| {
                    slot != itself
                        && s.card_behind(slot).is_some()
                        && any::on(s, slot, kind) > 0
                        && chosen.filter.matches_x(s, t, slot, player, &words, x)
                })
        }
        // "An instant or sorcery spell you control": a spell is controlled by whoever cast or
        // copied it, whoever owns it, and a copy of one is a spell with no card (see CR 112.1a).
        Zone::Stack => crate::casting::spells(s).filter(|slot| {
            slot != itself
                && s.controller(slot) == player
                && chosen.filter.matches_x(s, t, slot, player, &words, x)
        }),
        zone @ (Zone::Library
        | Zone::Hand
        | Zone::Graveyard
        | Zone::Exile
        | Zone::Nowhere
        | Zone::Merged
        | Zone::Outside | Zone::Ante) => {
            let mut cards = s.zone(ZoneKey::Of(player, zone));
            cards.remove(itself);
            cards.filter(|slot| {
                s.card_behind(slot).is_some()
                    && accepts_card(s, t, &chosen.filter, slot, (player, &words, x))
            })
        }
    }
}

/// Whether `filter` accepts the card in `slot`, which is in no zone of permanents or spells.
#[inline]
fn accepts_card<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    filter: &Filter,
    slot: L::Slot,
    of: (Seat, &Words, u32),
) -> bool {
    if filter.compares_names() {
        accepts_namesake(s, t, filter, slot, of)
    } else {
        let (player, words, x) = of;
        filter.matches_x(s, t, slot, player, words, x)
    }
}

/// Whether the card in `slot` passes `filter`, which may ask that it have the same name as a
/// permanent ([`Filter::SameNameAs`]): "discard a legendary card with the same name as a
/// legendary permanent you control". A cost is paid outside any resolution, so the permanents
/// are read from the battlefield (see CR 201.2a). Out of line: only a game with a card whose
/// cost asks comes here.
#[cold]
#[inline(never)]
fn accepts_namesake<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    filter: &Filter,
    slot: L::Slot,
    of: (Seat, &Words, u32),
) -> bool {
    let (player, words, x) = of;
    if let Filter::All(parts) = filter {
        (parts.iter()).all(|part| accepts_namesake(s, t, part, slot, of))
    } else if let Filter::SameNameAs(Objects::All {
        zone: Zone::Battlefield,
        filter,
    }) = filter
    {
        let names = s.names_of(t, slot);
        s.battlefield().iter().any(|&other| {
            filter.matches_x(s, t, other, player, words, x)
                && same_name(names, s.names_of(t, other))
        })
    } else {
        filter.matches_x(s, t, slot, player, words, x)
    }
}

/// The X a part's filter is read with: the colors of the spell the cost is on, for conspire's
/// "creatures you control that each share a color with it" (see CR 702.78a), and 0 for every
/// other filter. The spell's colors are its own wherever it is, in its caster's hand as its
/// cast is offered or on the stack as its cost is paid.
#[inline]
fn this_colors<L: Layout>(s: &State<L>, t: &GameTable, itself: L::Slot, chosen: &Chosen) -> u32 {
    if chosen.filter.reads_this_colors() {
        u32::from(s.colors(t, itself).0)
    } else {
        0
    }
}

/// The part `chosen` read as the legality check must read it within the cost whose parts are
/// `parts`: where those parts tap the source (`{T}`) and this part taps chosen permanents, the
/// source is not one of them, as though the part said "another". See
/// [CR 118.3](https://yawgatog.com/resources/magic-rules/#R1183): "a permanent that's already
/// tapped can't be tapped to pay a cost". The source can't be tapped for both parts, so a land
/// that is a Gate and costs "{T}, Tap an untapped Gate you control" needs a second Gate. In the same
/// way a permanent that has become a creature and costs "Sacrifice a creature, Return this
/// enchantment to its owner's hand" can't be the creature: it is not there to return once it is
/// sacrificed.
pub(crate) fn beside_source(action: CostAction, chosen: &Chosen, parts: &[CostPart]) -> Chosen {
    let source_pays = match action {
        CostAction::Tap => parts.contains(&CostPart::TAP),
        CostAction::Sacrifice => {
            parts.contains(&CostPart::RETURN_THIS) || parts.contains(&CostPart::SACRIFICE)
        }
        CostAction::Untap
        | CostAction::Discard
        | CostAction::Exile
        | CostAction::ExileAny
        | CostAction::ExileFromOneGraveyard
        | CostAction::Reveal
        | CostAction::RevealChoice
        | CostAction::RevealChosenOpponent
        | CostAction::RemoveCounter(_)
        | CostAction::ReturnToHand
        | CostAction::BeamUp { .. }
        | CostAction::Bottom
        | CostAction::PutOnTop
        | CostAction::RemoveCounters(..)
        | CostAction::RemoveCountersFromOne
        | CostAction::PutCounters(..)
        | CostAction::PutXCounters(_)
        | CostAction::Choose
        | CostAction::Exert
        | CostAction::Process
        | CostAction::PutExiledWithThis
        | CostAction::Unattach => false,
    };
    Chosen {
        other: chosen.other || source_pays,
        ..*chosen
    }
}

/// What a part does with `x` announced: "blight X" puts that many counters
/// ([`CostPart::puts_x_counters`]). See CR 107.3a: "While a spell is on the stack, any X in its mana
/// cost or in any alternative cost or additional cost it has equals the announced value." Before X
/// is announced the part keeps its own action, which any permanent its filter accepts can pay.
#[inline]
pub(in crate::casting) const fn announced(action: CostAction, x: u8) -> CostAction {
    if let CostAction::PutXCounters(kind) = action {
        CostAction::PutCounters(kind, x)
    } else {
        action
    }
}

/// Whether `player` has the objects to pay a part with
/// ([CR 118.3](https://yawgatog.com/resources/magic-rules/#R1183)): "A player can't pay a
/// cost without having the necessary resources to pay it fully." A part paid rather than
/// generic mana is always payable: its player may pay the mana.
pub(crate) fn payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    itself: L::Slot,
    action: CostAction,
    chosen: &Chosen,
) -> bool {
    payable_through(
        s,
        t,
        player,
        itself,
        action,
        chosen,
        s.words_as_spell(itself),
    )
}

/// Whether a cost read through its ability's word map can be paid.
pub(in crate::casting) fn payable_through<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    itself: L::Slot,
    action: CostAction,
    chosen: &Chosen,
    words: Words,
) -> bool {
    match chosen.measure {
        // The cards of a cost that processes are the opponents', counted below.
        Measure::Count(n)
            if !matches!(chosen.zone, Zone::Battlefield | Zone::Exile | Zone::Stack)
                && !action.takes_from_any_graveyard() =>
        {
            let x = this_colors(s, t, itself, chosen);
            let mut cards = s.zone(ZoneKey::Of(player, chosen.zone));
            cards.remove(itself);
            cards.at_least(usize::from(n), |slot| {
                s.card_behind(slot).is_some()
                    && accepts_card(s, t, &chosen.filter, slot, (player, &words, x))
            })
        }
        Measure::Count(n) if let Some(Taken { kind, .. }) = super::among::removes(action) => {
            let among = candidates_through(s, t, player, itself, action, chosen, words);
            super::among::total(s, t, among, kind) >= u64::from(n)
        }
        // X is bounded by `x_options` against the counters available on the battlefield.
        Measure::ExactlyX if super::among::removes(action).is_some() => true,
        Measure::Count(n) if action == CostAction::ExileFromOneGraveyard => {
            let able = candidates_through(s, t, player, itself, action, chosen, words);
            super::one_graveyard::payable(s, able, n)
        }
        Measure::Count(n) | Measure::AtLeast(n) => {
            s.count_objects(candidates_through(
                s, t, player, itself, action, chosen, words,
            )) >= u64::from(n)
        }
        Measure::DifferentNames(n) => {
            let able = candidates_through(s, t, player, itself, action, chosen, words);
            super::different_names::payable(s, t, able, n)
        }
        Measure::SameName(_) => {
            let able = candidates_through(s, t, player, itself, action, chosen, words);
            super::same_name::payable(s, t, able)
        }
        Measure::SharedColor(n) => {
            let able = candidates_through(s, t, player, itself, action, chosen, words);
            super::shared_color::payable(s, t, able, n)
        }
        Measure::SharedCardType(n) => {
            let able = candidates_through(s, t, player, itself, action, chosen, words);
            super::shared_card_type::payable(s, t, able, n)
        }
        Measure::SharedCreatureType(_) => {
            let able = candidates_through(s, t, player, itself, action, chosen, words);
            super::shared_type::payable(s, t, able)
        }
        // Crew's and saddle's cost are alike, so each creature counts here as for crew, which is
        // never less. [`super::crew::has_crew`] then asks which of the two the ability is.
        Measure::TotalPower(n) => {
            let purpose = power_purpose(s, itself);
            s.sum_objects(
                candidates_through(s, t, player, itself, action, chosen, words),
                |slot| crew_power(s, t, slot, purpose),
            ) >= u64::from(n)
        }
        Measure::CardTypes(n) => super::totals::payable(
            s,
            t,
            candidates_through(s, t, player, itself, action, chosen, words),
            super::Total::CardTypes(n),
        ),
        Measure::TotalManaValue(n) => super::totals::payable(
            s,
            t,
            candidates_through(s, t, player, itself, action, chosen, words),
            super::Total::ManaValue(n),
        ),
        Measure::ManaSymbols(n, colors) => super::totals::payable(
            s,
            t,
            candidates_through(s, t, player, itself, action, chosen, words),
            super::Total::ManaSymbols(n, colors),
        ),
        // Whichever X they come to: one object is enough for some X ([`super::exact_total`]).
        Measure::TotalManaValueX => {
            !candidates_through(s, t, player, itself, action, chosen, words).is_empty()
        }
        Measure::HalfUp => {
            let able = candidates_through(s, t, player, itself, action, chosen, words);
            s.count_objects(able) >= super::half_up::of(s, t, player, itself, chosen, words)
        }
        // Up to some number is paid with none, as harmonize's tap, and X may be 0. Evidence of a
        // spell's targets is 0 until they are chosen, and then read as evidence X.
        Measure::ExactlyX
        | Measure::TargetsManaValue
        | Measure::UpTo(_)
        | Measure::All
        | Measure::ForGeneric(_)
        | Measure::ForGenericX
        | Measure::ForMana => true,
        // "Sacrifice a Swamp and a Forest": a different permanent for each.
        Measure::EachOf(kinds) => {
            let kinds = Kinds::of_permanents(s, t, player, itself, action, chosen, kinds, words);
            kinds.completable(s, Bitboard::EMPTY)
        }
    }
}

/// What a creature is tapped for by a cost measured in total power of the object `itself`: to crew
/// for an ability of a permanent, and a spell's own cost, teamwork's (see CR 702.194a), for a card
/// that is no permanent, to which the creature adds its power alone.
pub(in crate::casting) fn power_purpose<L: Layout>(s: &State<L>, itself: L::Slot) -> Purpose {
    if s.permanent_at(itself).is_some() {
        Purpose::Crew
    } else {
        Purpose::TapCost
    }
}

/// Whether `player` has the `x` cards or permanents that a part of the additional cost of
/// casting `face`, the card in `slot`, takes as the announced X ([`CostPart::moves_x_objects`]).
/// See [CR 601.2h]: "Partial payments are not allowed. Unpayable costs can't be paid."
///
/// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
#[cold]
#[inline(never)]
pub(in crate::casting) fn x_objects_fit<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: crate::card::Castings,
    x: u64,
) -> bool {
    if face.additional_cost.contains(&CostPart::DiscardAtRandomX)
        && !super::random_discard::covers(s, player, slot, x)
    {
        return false;
    }
    if x > 0 && !x_counters_fit(s, t, player, slot, face, x) {
        return false;
    }
    let mut taking_x = (face.additional_cost.iter())
        .chain(
            costs
                .paid(face, t.keyed_grants())
                .flat_map(|option| option.parts().iter()),
        )
        .filter(|part| part.moves_x_objects());
    taking_x.all(|part| {
        let CostPart::Chosen(action, chosen) = part else {
            unreachable!("a part that takes X objects chooses them");
        };
        s.count_objects(candidates(s, t, player, slot, *action, chosen)) >= x
    })
}

/// Whether `player` controls a permanent that can get the `x` counters, one or more, that a part of
/// the additional cost of `face` puts on it ([`CostPart::puts_x_counters`]). It need not survive
/// them. See [CR 118.3]: "A player can't pay a cost without having the necessary resources to pay it
/// fully."
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
fn x_counters_fit<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    x: u64,
) -> bool {
    (face.additional_cost.iter()).all(|part| {
        let CostPart::Chosen(action @ CostAction::PutXCounters(_), chosen) = part else {
            return true;
        };
        // The counters a part puts are counted in a byte.
        u8::try_from(x).is_ok_and(|x| {
            !candidates(s, t, player, slot, announced(*action, x), chosen).is_empty()
        })
    })
}

/// What a cost that untaps chosen permanents does to the ability's source by its own {T} or {Q}.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::casting) enum SourceStatus {
    Unchanged,
    /// {T} taps it, so it may be one of the tapped permanents chosen, since a player pays the
    /// parts of a cost in any order (see CR 601.2h).
    Tapped,
    /// {Q} untaps it, so it can't be untapped again for the other part (see [CR 701.26b]): "Only
    /// tapped permanents can be untapped."
    ///
    /// [CR 701.26b]: https://yawgatog.com/resources/magic-rules/#R70126b
    Untapped,
}

impl SourceStatus {
    pub(in crate::casting) fn of(cost: &Cost) -> Self {
        if cost.does(CostAction::Tap) {
            Self::Tapped
        } else if cost.untaps() {
            Self::Untapped
        } else {
            Self::Unchanged
        }
    }
}

/// Whether `player` can pay the part `chosen` that untaps permanents ([`CostPart::untap_n`]) with
/// permanents tapped by now (see [CR 118.3]): "A player can't pay a cost without having the
/// necessary resources to pay it fully." What the cost does to the ability's source `itself`
/// decides whether that is one of them ([`SourceStatus`]).
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
pub(in crate::casting) fn untap_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    itself: L::Slot,
    chosen: &Chosen,
    words: Words,
    source: SourceStatus,
) -> bool {
    let Measure::Count(n) = chosen.measure else {
        unreachable!("the card table refuses a cost the engine cannot pay");
    };
    let mut able = candidates_through(s, t, player, itself, CostAction::Untap, chosen, words);
    // A stun counter on it is removed instead (see CR 122.1d), and it stays tapped.
    if source == SourceStatus::Untapped && s.counters_of(itself, CounterKind::Stun).is_zero() {
        able.remove(itself);
    }
    if source == SourceStatus::Tapped
        && s.permanent_at(itself).is_some()
        && s.controller(itself) == player
        && chosen.filter.matches(s, t, itself, player, &words)
        && (!crate::continuous::rule_change::permanent_cant_remove_counters(
            s,
            t,
            itself,
            CounterKind::Stun,
        ) || s.counters_of(itself, CounterKind::Stun).is_zero())
    {
        able.insert(itself);
    }
    s.count_objects(able) >= u64::from(n)
}

/// Whether `slot` is tapped and can be untapped to pay an untap cost (see CR 118.3, see CR 122.1d).
fn can_untap_to_pay<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    s.object(slot).is_tapped()
        && !crate::continuous::rule_change::cant_untap(s, t, slot)
        && (!crate::continuous::rule_change::permanent_cant_remove_counters(
            s,
            t,
            slot,
            CounterKind::Stun,
        ) || s.counters_of(slot, CounterKind::Stun).is_zero())
}

/// What a player is asked as they choose the objects of a part: the prompts that exist are
/// crew's, which every cost measured in total power is asked with, a waterbend cost's, delve's and the objects taken by other costs.
pub(crate) fn purpose(action: CostAction, chosen: &Chosen) -> Purpose {
    match (action, chosen.measure) {
        (CostAction::Tap, Measure::TotalPower(_)) => Purpose::Crew,
        (CostAction::Tap, Measure::ForMana) => Purpose::Convoke,
        (CostAction::Tap, Measure::ForGeneric(_))
            if crate::casting::convoke::improvises(action, chosen) =>
        {
            Purpose::Improvise
        }
        (CostAction::Tap, Measure::ForGeneric(_) | Measure::ForGenericX) => Purpose::Waterbend,
        (CostAction::Exile, Measure::ForGeneric(_)) => Purpose::Delve,
        (CostAction::Exile, Measure::Count(_) | Measure::ExactlyX | Measure::CardTypes(_))
            if chosen.other =>
        {
            Purpose::ExileOtherCost
        }
        (
            CostAction::Exile,
            Measure::Count(_)
            | Measure::ExactlyX
            | Measure::CardTypes(_)
            | Measure::AtLeast(_)
            | Measure::TotalManaValue(_)
            | Measure::ManaSymbols(..)
            | Measure::TotalManaValueX,
        )
        | (CostAction::ExileAny | CostAction::ExileFromOneGraveyard, Measure::Count(_)) => {
            Purpose::ExileCost
        }
        (
            CostAction::ReturnToHand | CostAction::BeamUp { .. },
            Measure::Count(_) | Measure::ExactlyX,
        ) => Purpose::ReturnToHandCost,
        (
            CostAction::Sacrifice,
            Measure::Count(_)
            | Measure::ExactlyX
            | Measure::AtLeast(_)
            | Measure::DifferentNames(_)
            | Measure::SameName(_)
            | Measure::EachOf(_)
            | Measure::UpTo(_)
            | Measure::All
            | Measure::HalfUp,
        ) => Purpose::Sacrifice,
        (
            CostAction::Tap,
            Measure::Count(1) | Measure::AtLeast(_) | Measure::SharedCreatureType(_),
        ) => Purpose::TapCost,
        (CostAction::Tap, Measure::ExactlyX) => Purpose::TapX,
        (CostAction::Untap, Measure::Count(_)) => Purpose::UntapCost,
        (CostAction::Process | CostAction::PutExiledWithThis, Measure::Count(_)) => {
            Purpose::Process
        }
        (CostAction::RemoveCounter(_), Measure::Count(_) | Measure::ExactlyX)
        | (CostAction::RemoveCountersFromOne, Measure::ExactlyX) => Purpose::RemoveCountersAmong,
        (
            CostAction::PutCounters(CounterKind::MinusOne, _)
            | CostAction::PutXCounters(CounterKind::MinusOne),
            Measure::Count(_),
        ) => Purpose::Blight,
        (
            CostAction::Tap
            | CostAction::PutCounters(..)
            | CostAction::PutXCounters(_)
            | CostAction::Choose
            | CostAction::Reveal
            | CostAction::Bottom,
            Measure::Count(_),
        )
        | (CostAction::Reveal, Measure::SharedColor(_) | Measure::ExactlyX) => Purpose::Choose,
        (
            CostAction::Discard | CostAction::PutOnTop,
            Measure::Count(_)
            | Measure::ExactlyX
            | Measure::DifferentNames(_)
            | Measure::SameName(_),
        ) => Purpose::Discard,
        _ => unreachable!("the card table refuses a cost the engine cannot pay"),
    }
}

/// Whether `n` of `able`, the permanents a part may tap, can be left out of the mana payment
/// so that `pays` still covers it. `pays` is asked with the permanents that may not tap for
/// mana: `exclude` and the ones kept for the part.
///
/// [CR 601.2g](https://yawgatog.com/resources/magic-rules/#R6012g): "Mana abilities must be
/// activated before costs are paid." A permanent tapped for mana is then a tapped one, and
/// see [CR 118.3]: "a permanent that's already tapped can't be tapped to pay a cost".
///
/// A stack of tokens is one slot for several objects, so where `able` holds one, nothing is
/// kept back.
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
pub(in crate::casting) fn tap_beside_mana<L: Layout>(
    s: &State<L>,
    able: Bitboard<L::Slot>,
    n: u16,
    exclude: Bitboard<L::Slot>,
    pays: &impl Fn(Bitboard<L::Slot>) -> bool,
) -> bool {
    if s.count_objects(able) != u64::from(able.count()) {
        return pays(exclude);
    }
    keep_back(able, n, exclude, pays)
}

/// [`tap_beside_mana`]'s search: every way to keep `n` of `able` back, stopping at the first
/// that pays. Keeping more back never helps a payment, so a set that fails ends its branch.
fn keep_back<S: crate::ids::SlotId>(
    able: Bitboard<S>,
    n: u16,
    exclude: Bitboard<S>,
    pays: &impl Fn(Bitboard<S>) -> bool,
) -> bool {
    if able.count() < u32::from(n) {
        return false;
    }
    if n == 0 {
        return pays(exclude);
    }
    let mut every = exclude;
    every |= able;
    if pays(every) {
        return true;
    }
    if able.count() == u32::from(n) || !pays(exclude) {
        return false;
    }
    // The sets without a slot already tried: each set of `n` is asked once.
    let rest = std::cell::Cell::new(able);
    able.any(|slot| {
        let mut others = rest.get();
        others.remove(slot);
        rest.set(others);
        let mut kept = exclude;
        kept.insert(slot);
        keep_back(others, n - 1, kept, pays)
    })
}
