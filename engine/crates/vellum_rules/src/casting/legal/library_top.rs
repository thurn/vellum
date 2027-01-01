//! Casts from the top of a library that a rule change lets a player make
//! ([`Governed::CastFromLibraryTop`]), for the card's own costs or for life, or once each turn
//! ([`Governed::CastFromLibraryTopOnceEachTurn`]), or with haste
//! ([`Governed::CastFromLibraryTopWithHaste`]). Those that ask for a cost paid with objects beside
//! the card's own costs ([`Governed::CastFromLibraryTopWithParts`]) are ways of their own
//! ([`super::ways::added`]).
//!
//! Implements: none. Reads the rule changes that permit a cast (see CR 601.3).

use vellum_card::{
    Castings, ChosenKind, CounterKind, Filter, Governed, Keywords, Modification, Stat, StatValue,
    Types, When, Words,
};
use vellum_kernel::effects::Resolved;
use vellum_kernel::reference::Spell;

use crate::bitboard::Bitboard;
use crate::card::{Face, FaceIx};
use crate::continuous::rule_change::{self, Spelled};
use crate::decision::{OPTIONS, Opt, Refusal};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret;
use crate::layout::Layout;
use crate::state::{Duration, LayerChange, RuleId, RuleKind, State, Zone};
use crate::table::{Capability, GameTable};

use super::super::card_stats::stat_as;
use super::super::costs::{From, option_sets};
use super::refusal::{checked, keep_furthest};
use super::ways::{Ways, free_by_rule};
use super::{Situation, copies, given_conspire, refused, special};

/// The top card of `player`'s library, if a rule change in force for them lets them cast a
/// face of it from there, as "You may cast creature spells from the top of your library."
/// does, or cast it face down with morph or disguise (see [CR 601.3]): "A player can begin to
/// cast a spell only if a rule or effect allows that player to cast it". The rule's filter reads
/// the face's own characteristics. Out of line: only a game with such a rule comes here.
///
/// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads each face the card may be cast as"
)]
pub(super) fn source<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Bitboard<L::Slot> {
    let Some(top) = s.library_cards_from_top(player).next() else {
        return Bitboard::EMPTY;
    };
    let castable = copies::castable_def(s, t, top, From::Priority).is_some_and(|def| {
        let permitted = |face| permits(s, t, player, top, face, false);
        // For a cost paid with objects beside its other costs.
        let open = super::ways::added::open(s, t, player, top);
        let added = |face| open.accepts(face, t.keyed_grants());
        def.face_ixs().map(|f| def.face(f)).any(|face| {
            face.playable()
                && (permitted(face) || permits(s, t, player, top, face, true) || added(face))
        }) || t.can(Capability::Morph)
            && special::face_down_face(def.front())
                .is_some_and(|down| permitted(def.face(down)) || added(def.face(down)))
    });
    if castable {
        Bitboard::single(top)
    } else {
        Bitboard::EMPTY
    }
}

/// Whether a rule change in force for `player` lets them cast `face` of the card in `slot` from
/// the top of their library, for life rather than its mana cost if `pay_life`: its filter accepts
/// the spell's own characteristics (see CR 601.3). A face with {X} in its mana cost passes if some
/// X makes the filter accept it ([`library_least_x`]).
#[cold]
#[inline(never)]
pub(super) fn permits<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    pay_life: bool,
) -> bool {
    if pay_life {
        if !in_own_library(s, player, slot) {
            return false;
        }
        // X is 0 when life pays for the spell (see CR 107.3b).
        rules(s, t, player, (slot, face), false).any(|(spells, life, makers)| {
            life && accepts(s, t, player, slot, spells, face, 0, makers)
        })
    } else {
        library_least_x(s, t, player, slot, face, false).is_some()
    }
}

/// The least X with which a rule change in force for `player` lets them cast `face` of the card in
/// `slot`, which is on top of their library, for its costs, or none if no X does. X counts in the
/// mana value of the spell (see CR 202.3e), so "cast spells with mana value 4 or greater from the
/// top of your library" asks for a large enough X. A face with no {X} has an X of 0. Once the cast
/// has `begun`, the card is on the stack and the cast has used its permission for this turn, so a
/// used one counts ([`use_library_permission`]).
#[cold]
#[inline(never)]
pub(in crate::casting) fn library_least_x<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    begun: bool,
) -> Option<u8> {
    // An effect that lets the player play the top card of an opponent's library, which is their own
    // in the shared-deck format, asks for no X.
    if !begun && super::their_library::permission(s, t, player, slot).is_some() {
        return Some(0);
    }
    if !in_own_library(s, player, slot) {
        return None;
    }
    rules(s, t, player, (slot, face), begun).next()?;
    let last = if face.cost.x > 0 { u8::MAX } else { 0 };
    (0..=last).find(|&x| {
        rules(s, t, player, (slot, face), begun).any(|(spells, life, makers)| {
            !life && accepts(s, t, player, slot, spells, face, x.into(), makers)
        })
    })
}

/// The least X that the permission to cast `face` of the card in `slot` for its costs asks for,
/// if it is in a library ([`library_least_x`]), or 0. No other permission asks for one, so a cast
/// for life or during a resolution (`from`) has none.
#[cold]
#[inline(never)]
pub(super) fn asked_x<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    from: From,
) -> u8 {
    if from == From::Priority && s.object(slot).zone() == Zone::Library {
        library_least_x(s, t, player, slot, face, false).unwrap_or(0)
    } else {
        0
    }
}

/// Whether a permission to cast `face` of the card in `slot` from the top of `player`'s library lets
/// them cast it as though it had flash, as "If you cast a spell this way, you may cast it as though
/// it had flash." says ([CR 601.3b]): "If an effect allows a player to cast a spell with certain
/// qualities as though it had flash, that player may consider any choices to be made during that
/// spell's proposal that may cause that spell's qualities to change." The flash belongs to that permission,
/// so a spell only another one accepts keeps its own timing.
///
/// [CR 601.3b]: https://yawgatog.com/resources/magic-rules/#R6013b
#[cold]
#[inline(never)]
pub(in crate::casting) fn library_as_instant<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> bool {
    // Once its cast has begun, the spell remembers that it came from there.
    let from_top = if s.object(slot).zone() == Zone::Stack {
        s.cast_from(slot) == Some(Zone::Library) && in_own_library(s, player, slot)
    } else {
        s.library_cards_from_top(player).next() == Some(slot)
    };
    if !from_top {
        return false;
    }
    let last = if face.cost.x > 0 { u8::MAX } else { 0 };
    let in_force = rule_change::permissions(s, t, player, RuleKind::CastFromLibraryTop);
    in_force
        .iter()
        .filter(|&id| t.rule(id).when == When::AsInstant)
        .filter_map(|id| Some((id, permission(t, id)?.0)))
        .any(|(id, spells)| {
            let makers = OfMakers {
                linked: all_linked_types(s, t, player, id, spells, true),
                chosen_type: has_a_chosen_type(s, t, player, id, spells, (slot, face)),
            };
            (0..=last).any(|x| accepts(s, t, player, slot, spells, face, x.into(), makers))
        })
}

/// Whether the card in `slot`, in a library or cast from one, is of `player`'s own library, which the
/// rule changes about "the top of your library" are about.
fn in_own_library<L: Layout>(s: &State<L>, player: Seat, slot: L::Slot) -> bool {
    s.shares_zones() || s.object(slot).owner() == Some(player)
}

/// What the filter of a permission may ask of the permanents that make it, for one face being cast.
#[derive(Clone, Copy, Default)]
struct OfMakers {
    /// The card types of the cards exiled with them ([`linked_types`]).
    linked: Types,
    /// Whether the face has the creature type that one of them chose as it entered
    /// ([`has_a_chosen_type`]).
    chosen_type: bool,
}

/// Whether a permission accepts the card in `slot` cast as `face` with `x` as the value of X: its
/// filter asks for the spell's own characteristics, among them its power ([`stat_as`]), and
/// whether it shares a card type with a card exiled with the permanent that permits the cast, or
/// is of the creature type that permanent chose (`makers`). The types are those of the face being
/// cast, so an exiled artifact card permits The Omenkeel, the back of Cosima, God of the Voyage.
#[allow(clippy::too_many_arguments)]
fn accepts<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    spells: Filter,
    face: &Face,
    x: u64,
    makers: OfMakers,
) -> bool {
    if let Filter::All(parts) = spells {
        (parts.iter()).all(|&part| accepts(s, t, player, slot, part, face, x, makers))
    } else if let Filter::SharesCardTypeWith(_) = spells {
        face.types.intersects(makers.linked)
    } else if spells == Filter::Chosen(ChosenKind::CreatureType) {
        makers.chosen_type
    } else if let Filter::Stat {
        stat: Stat::Power,
        cmp,
        value: StatValue::Number(n),
    } = spells
    {
        cmp.holds_wide(stat_as(s, t, slot, face, false), i64::from(n))
    } else {
        rule_change::accepts_cast(s, t, player, slot, spells, face, x)
    }
}

/// The card types of the cards exiled with `maker`, a permanent that lets `player` cast the
/// spells `spells` accepts, if that filter reads them (see [CR 607.2a]): "The second ability
/// refers only to cards in the exile zone that were put there as a result of an instruction to
/// exile them in the first ability." None, with no more work, if it doesn't.
///
/// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
fn linked_types<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    maker: L::Slot,
    player: Seat,
    spells: Filter,
) -> Types {
    spells
        .shares_card_type_with()
        .map_or(Types::NONE, |objects| {
            interpret::types_among_for(s, t, maker, player, objects)
        })
}

/// The [`linked_types`] of every permanent that makes the rule change `id` for `player`, or of
/// those not used this turn unless `used_too`. None, with no more work, if `spells` reads none.
fn all_linked_types<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    id: RuleId,
    spells: Filter,
    used_too: bool,
) -> Types {
    let mut types = Types::NONE;
    if spells.shares_card_type_with().is_none() {
        return types;
    }
    let mut add = |maker| types = types.union(linked_types(s, t, maker, player, spells));
    if used_too {
        rule_change::library_makers(s, t, player, id).for_each(&mut add);
    } else {
        rule_change::unused_library_makers(s, t, player, id).for_each(|(maker, _)| add(maker));
    }
    types
}

/// Whether the card in `slot`, cast as `face`, has the creature type that some permanent making the rule change `id` for
/// `player` chose as it entered (see [CR 607.2d]): "The second ability refers only to a choice made
/// as a result of the first ability." So a permanent that chose none permits nothing, not even a
/// changeling. False, with no more work, if `spells` doesn't ask.
///
/// [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d
fn has_a_chosen_type<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    id: RuleId,
    spells: Filter,
    (slot, face): (L::Slot, &Face),
) -> bool {
    if !spells.reads_chosen() {
        return false;
    }
    // An effect such as "creature cards you own that aren't on the battlefield are every creature
    // type" changes what the spell would be.
    let spelled = Spelled::of(s, t, player, slot, face, Castings::NONE);
    let (types, subtypes) = spelled.map_or_else(
        || {
            (
                face.types,
                t.subtypes().of(face.subtypes.read(&Words::NONE)),
            )
        },
        |spelled| (spelled.types, spelled.subtypes),
    );
    rule_change::library_makers(s, t, player, id).any(|maker| {
        s.chosen_of(maker, vellum_card::ChosenKind::CreatureType)
            .is_some_and(|value| {
                value.is_of(
                    t,
                    types,
                    spelled
                        .as_ref()
                        .map_or_else(|| face.defined_colors(), |c| c.colors),
                    subtypes,
                )
            })
    })
}

/// The spells the rule change `id` lets a player cast from the top of their library, whether it
/// asks for life, and whether it lets them cast only one each turn. None for one that asks for a cost
/// beside the spell's others, whose casts are ways of their own ([`super::ways::added`]).
fn permission(t: &GameTable, id: RuleId) -> Option<(Filter, bool, bool)> {
    let what = t.rule(id).what;
    if let Governed::CastFromLibraryTop { spells, pay_life } = what {
        Some((spells, pay_life, false))
    } else if let Governed::CastTopWithCounter { spells, .. } = what {
        Some((spells, false, false))
    } else if let Governed::CastFromLibraryTopOnceEachTurn { spells } = what {
        Some((spells, false, true))
    } else if let Governed::PlayFromLibraryTopOnceEachTurn { cards } = what {
        Some((cards, false, true))
    } else if let Governed::CastFromLibraryTopWithHaste(spells) = what {
        Some((spells, false, false))
    } else if let Governed::CastFromLibraryTopWithParts { .. } = what {
        None
    } else {
        unreachable!("a rule of kind CastFromLibraryTop")
    }
}

/// The spells each such rule change in force for `player` accepts, whether it asks for life, and
/// what its filter asks of the permanents that make it for `cast`, a card and the face it is cast as. One for a spell each turn is left out once each permanent that makes it for
/// the player has been used this turn, unless a cast has `begun`, and only the types of those not
/// used count. A filter asks for a shared or a chosen type at most beside what is the same for every
/// permanent that makes the rule, so some permanent accepts a spell if all of them together do.
fn rules<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
    player: Seat,
    cast: (L::Slot, &'a Face),
    begun: bool,
) -> impl Iterator<Item = (Filter, bool, OfMakers)> + 'a {
    let in_force = rule_change::permissions(s, t, player, RuleKind::CastFromLibraryTop);
    in_force.iter().filter_map(move |id| {
        let (spells, pay_life, once) = permission(t, id)?;
        let used_too = !once || begun;
        if !used_too && rule_change::unused_library_maker(s, t, player, id).is_none() {
            return None;
        }
        let makers = OfMakers {
            linked: all_linked_types(s, t, player, id, spells, used_too),
            chosen_type: has_a_chosen_type(s, t, player, id, spells, cast),
        };
        Some((spells, pay_life, makers))
    })
}

/// What a cast takes from the permission it relies on.
#[derive(Clone, Copy)]
pub(in crate::casting) struct Relied<L: Layout> {
    /// The card whose permission gives the spell haste ([`begin_with_haste`]).
    haste_from: Option<L::Card>,
    /// The permanent whose permission it is, where an ability linked to the permission may trigger.
    pub maker: Option<L::Slot>,
}

impl<L: Layout> Default for Relied<L> {
    fn default() -> Self {
        Relied {
            haste_from: None,
            maker: None,
        }
    }
}

/// Does what the permission `relied` on says of `spell`, just put onto the stack under it: the spell
/// gains haste, or an ability linked to the permission triggers.
#[inline]
pub(in crate::casting) fn begin_under<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    relied: Relied<L>,
    spell: Spell<L>,
) -> Result<(), Full> {
    begin_with_haste(s, t, player, relied.haste_from, spell)?;
    match relied.maker {
        Some(maker) => crate::stack::trigger::played_this_way(s, t, player, maker, spell.into()),
        None => Ok(()),
    }
}

/// Uses up the permission for one spell each turn that `player` begins to cast `face` of the card
/// in `slot`, still on top of their library, for its costs. It is chosen before the card
/// moves, because paying may change the spell's power or remove the permanent that permits the
/// cast (see [CR 601.3]): "A player can begin to cast a spell only if a rule or effect allows that
/// player to cast it". A permission that lets the player cast it from there any number of times is
/// used before one for each turn, unless a linked ability triggers on the use of the latter, as
/// "When you do, create a Food token" does, and among those one that gives the spell haste
/// ([`Governed::CastFromLibraryTopWithHaste`]), and then one with a linked ability that triggers on
/// the cast ([`crate::stack::trigger::played_this_way`]). What [`begin_under`] needs of it is
/// returned.
///
/// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
pub(in crate::casting) fn use_library_permission<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
) -> Result<Relied<L>, Full> {
    if super::their_library::permission(s, t, player, slot).is_some() {
        // An effect that lets them play it from there any number of times is used before these.
        return Ok(Relied::default());
    }
    let face = s.copiable(slot).turned(t, face).face(t);
    let last = if face.cost.x > 0 { u8::MAX } else { 0 };
    let in_force = rule_change::permissions(s, t, player, RuleKind::CastFromLibraryTop);
    let mut unused = None;
    let mut unlimited = false;
    let mut relied = Relied::default();
    for id in in_force.iter() {
        let Some((spells, pay_life, once)) = permission(t, id) else {
            continue;
        };
        if pay_life {
            continue;
        }
        let chosen_type = has_a_chosen_type(s, t, player, id, spells, (slot, face));
        let accepted = |linked| {
            let makers = OfMakers {
                linked,
                chosen_type,
            };
            (0..=last).any(|x| accepts(s, t, player, slot, spells, face, x.into(), makers))
        };
        if !once {
            // An effect may have started it, with no permanent that makes it.
            if accepted(all_linked_types(s, t, player, id, spells, true)) {
                if matches!(t.rule(id).what, Governed::CastFromLibraryTopWithHaste(_)) {
                    // With no permanent that makes it, the card being cast stands for the effect.
                    let maker = rule_change::library_makers(s, t, player, id).next();
                    let source = maker.unwrap_or(slot);
                    return Ok(Relied {
                        haste_from: Some(s.definition(source).record(t).0),
                        maker: None,
                    });
                }
                unlimited = true;
                if relied.maker.is_none() && crate::stack::trigger::hears_plays(t) {
                    relied.maker = rule_change::library_makers(s, t, player, id)
                        .find(|&maker| crate::stack::trigger::triggers_this_way(s, t, maker));
                }
            }
        } else if unused.is_some_and(|(maker, _)| {
            let linked = crate::stack::trigger::triggers_this_way(s, t, maker);
            linked
                || !matches!(
                    t.rule(id).what,
                    Governed::PlayFromLibraryTopOnceEachTurn { .. }
                )
        }) {
            // Every one permits the cast, and the first is used, or the first with a linked ability.
        } else if spells.shares_card_type_with().is_none() {
            if accepted(Types::NONE) {
                unused = rule_change::unused_library_maker(s, t, player, id).or(unused);
            }
        } else {
            // Each permanent accepts only what shares a type with the cards exiled with itself.
            // The one with the fewest types is used, since it permits the least afterwards.
            unused = rule_change::unused_library_makers(s, t, player, id)
                .map(|made| (made, linked_types(s, t, made.0, player, spells)))
                .filter(|&(_, types)| accepted(types))
                .min_by_key(|(_, types)| types.0.count_ones())
                .map(|(made, _)| made);
        }
    }
    if let Some((maker, ability)) = unused
        && (!unlimited || crate::stack::trigger::triggers_this_way(s, t, maker))
    {
        s.mark_ability_used(maker, ability)?;
        relied.maker = Some(maker);
    }
    Ok(relied)
}

/// "If you cast a creature spell this way, it gains haste until end of turn.", of `spell`, just put
/// onto the stack under the permission of a permanent that is the card `source`
/// ([`use_library_permission`]). The permanent it becomes has haste (see [CR 400.7a]): "Effects from
/// spells, activated abilities, and triggered abilities that change the characteristics or
/// controller of a permanent spell on the stack continue to apply to the permanent that spell
/// becomes."
///
/// [CR 400.7a]: https://yawgatog.com/resources/magic-rules/#R4007a
#[inline]
fn begin_with_haste<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    source: Option<L::Card>,
    spell: Spell<L>,
) -> Result<(), Full> {
    let Some(source) = source else {
        return Ok(());
    };
    let haste = Modification::AddKeywords(Keywords::HASTE);
    let change = LayerChange::resolve(haste, t, player, &Words::NONE, &|_| None)?;
    if let Resolved::Apply(change) = change {
        s.start_layer_on_spell(source, spell, change, Duration::EndOfTurn)?;
    }
    Ok(())
}

/// The counter that the creature enters with if `player` casts `face` of the card in `slot`, still on
/// top of their library, for `costs`: "If you cast a creature spell this way, that creature enters with
/// an additional +1/+1 counter on it." ([`Governed::CastTopWithCounter`]). A player who may cast the
/// card from there in another way too would choose which permission they use (see [CR 601.3]), and
/// this takes the one that gives a counter. None for a spell that is no creature, and for a cast that
/// another permission alone allows: one for life, or for a cost paid beside the spell's own.
///
/// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
pub(in crate::casting) fn counter_of_cast<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
    costs: Castings,
) -> Option<CounterKind> {
    let on_top = s.library_cards_from_top(player).next() == Some(slot);
    if !on_top
        || !in_own_library(s, player, slot)
        || costs.added_way().is_some()
        || costs.is_free() && costs_life(s, t, player, slot, face)
    {
        return None;
    }
    let face = s.copiable(slot).turned(t, face).face(t);
    if !face.types.contains(Types::CREATURE) {
        return None;
    }
    let last = if face.cost.x > 0 { u8::MAX } else { 0 };
    let in_force = rule_change::permissions(s, t, player, RuleKind::CastFromLibraryTop);
    in_force.iter().find_map(|id| {
        let Governed::CastTopWithCounter { spells, counter } = t.rule(id).what else {
            return None;
        };
        let makers = OfMakers::default();
        (0..=last)
            .any(|x| accepts(s, t, player, slot, spells, face, x.into(), makers))
            .then_some(counter)
    })
}

/// Whether casting `face` of the card in `slot` with [`crate::card::Castings::FREE`], the
/// alternative cost a rule change gives, costs `player` life equal to its mana value: a rule
/// change lets them cast it from the top of their library for that life, and none lets them
/// cast it from there and also pays for it with nothing, which costs less. So does the
/// permission of a permanent that exiled the card and asks for that life, or of an effect.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
pub(in crate::casting) fn costs_life<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
) -> bool {
    face_costs_life(s, t, player, slot, s.copiable(slot).turned(t, face).face(t))
}

/// [`costs_life`] of a face already read.
pub(in crate::casting) fn face_costs_life<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
) -> bool {
    let zone = s.object(slot).zone();
    zone == Zone::Library
        && permits(s, t, player, slot, face, true)
        && !free(s, t, player, slot, face)
        || zone == Zone::Graveyard
            && super::super::graveyard::permits_for_life(s, t, player, slot, face)
            && !(free_by_rule(s, t, player, slot, face)
                && super::super::graveyard::permits(s, t, player, slot, face, Castings::FREE, 0))
        || super::super::exiled::asks_life(s, t, player, slot)
}

/// The life `player` would pay to cast the card in `slot` from the top of their library, or from
/// wherever a permission for life lets them, now rather than its mana cost, whatever its
/// timing: the mana value of `face`, the one cast, where a rule change asks for it. None for any
/// other card. The card in the player's view shows it, for its front, in place of the mana cost.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face that would be cast (see CR 709.3b)"
)]
pub fn life_cost_for_mana<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
) -> Option<u8> {
    let on_top =
        t.can(Capability::LibraryTop) && s.library_cards_from_top(player).next() == Some(slot);
    let elsewhere = (t.can(Capability::CastsExiled)
        && matches!(s.object(slot).zone(), Zone::Exile | Zone::Graveyard))
        || (t.can(Capability::CastsFromGraveyard)
            && t.can(Capability::AlternativeCostRule)
            && s.object(slot).zone() == Zone::Graveyard);
    if !on_top && !elsewhere {
        return None;
    }
    let face = s.copiable(slot).turned(t, face).face(t);
    (face.playable()
        && !face.types.intersects(vellum_card::Types::LAND)
        && face_costs_life(s, t, player, slot, face))
    .then(|| face.cost.mana_value())
}

/// Whether `player` may cast `face` of the top card of their library in `slot` for nothing: by
/// a permission that asks for no life, and a rule change that gives the free cost.
fn free<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, slot: L::Slot, face: &Face) -> bool {
    t.can(Capability::AlternativeCostRule)
        // X is 0 when the spell is cast for nothing (see CR 107.3b).
        && library_least_x(s, t, player, slot, face, false) == Some(0)
        && free_by_rule(s, t, player, slot, face)
}

/// Appends the casts of `face`, which [`costs_life`], from the top of the library or from exile
/// for life equal to its mana value rather than its mana cost, with any of the face's additional costs and none of its
/// alternative costs (see CR 118.9a). X is 0 (see CR 107.3b), and a player without the life is
/// offered none (see CR 119.4), which `parts::spell_payable` checks.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
pub(super) fn life_options<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face: FaceIx,
    ways: Ways,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let def_face = s.copiable(slot).turned(t, face).face(t);
    for costs in option_sets::<false>(def_face, true, || false, |_| false) {
        let costs = costs.with_free();
        if refused(
            s,
            t,
            now,
            slot,
            face,
            costs,
            From::PriorityFree,
            ways.increase,
        )
        .is_none()
        {
            given_conspire::push(
                s,
                t,
                now,
                slot,
                face,
                costs,
                From::PriorityFree,
                ways.increase,
                out,
            )?;
        }
    }
    Ok(())
}

/// Why none of the casts [`life_options`] lists can be made now: the furthest refusal among
/// them, or none if one can.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
pub(super) fn life_refusal<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L>,
    slot: L::Slot,
    face: FaceIx,
    ways: Ways,
    prohibited: &mut bool,
) -> Option<Refusal<L>> {
    let def_face = s.copiable(slot).turned(t, face).face(t);
    let mut most = Some(Refusal::Timing { by: None });
    for costs in option_sets::<false>(def_face, true, || false, |_| false) {
        let costs = costs.with_free();
        let from = From::PriorityFree;
        let refusal = checked(
            s,
            t,
            now,
            slot,
            face,
            costs,
            from,
            ways.increase,
            prohibited,
        )?;
        keep_furthest(&mut most, refusal);
    }
    most
}

/// `s` as `player` casts any of `cards` that are in their library, and those cards: the same state,
/// but the top card of the library lends no permanent its abilities
/// ([`vellum_card::LentFrom::LibraryTop`]). The first thing its caster does is to put the card on
/// the stack (see CR 601.2a), and until the spell becomes cast no card that is on top after it is
/// revealed (see CR 401.5), so no ability lent from there makes mana for it. `None` if the
/// top card lends nothing now, or if none of `cards` is in the library.
#[cold]
#[inline(never)]
pub(super) fn unlent<L: Layout>(
    s: &State<L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
) -> Option<(State<L>, Bitboard<L::Slot>)> {
    let cards = cards & s.in_zone(Zone::Library);
    let top = s.library_cards_from_top(player).next()?;
    if cards.is_empty() || !s.known_to_all(top) || !s.grant_rows().iter().any(|row| row.is_lent()) {
        return None;
    }
    // A card that one player doesn't know lends nothing, and an opponent's knowledge of it changes
    // nothing else about what `player` can cast.
    let opponent = s.opponents_of(player).in_seat_order().next()?;
    let mut unlent = s.clone();
    unlent.forget(opponent, top);
    Some((unlent, cards))
}

/// Appends the casts of the cards of `cards` in the library whose top card lends its abilities,
/// without the mana those make ([`unlent`]), and returns the other cards.
#[cold]
#[inline(never)]
pub(super) fn options_unlent<L: Layout, const TARGETS: bool, const SEARCH: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    cards: Bitboard<L::Slot>,
    from: From,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<Bitboard<L::Slot>, Full> {
    let Some((unlent, held)) = unlent(s, now.player, cards) else {
        return Ok(cards);
    };
    let apart = Situation {
        for_energy: now.for_energy,
        ..Situation::of(now.player)
    };
    super::cast_options::<L, TARGETS, SEARCH>(&unlent, t, &apart, held, from, out)?;
    apart.complete()?;
    Ok(cards & !held)
}
