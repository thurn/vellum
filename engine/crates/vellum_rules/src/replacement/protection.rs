//! Protection (see [CR 702.16]): what a permanent with protection from a quality is safe from.
//!
//! A permanent's protection is part of its layer results (`Derived::protection`), given in layer 6
//! by the effects that grant it. A quality the results have no bit for, such as "Goblins" or
//! "multicolored", is read from the permanent's own face, or from the row of the table of grants
//! that gives it ([`State::protection_rows`]). Each of the four
//! parts of the ability is read where the rule it changes is:
//!
//! - damage (see [CR 702.16e]), a prevention effect applied to the damage proposal
//!   ([`crate::replacement::damage`]);
//! - targets ([CR 702.16b]), as they are chosen and again as the spell or ability resolves
//!   ([`crate::casting::targets`]'s candidates);
//! - Auras and Equipment (see [CR 702.16c] and see [CR 702.16d]), as state-based actions
//!   ([`crate::sba`]);
//! - blockers ([CR 702.16f]), as blocks are declared ([`crate::combat`]).
//!
//! While no effect gives protection, the layers leave [`Replaces::PROTECTION`] clear and each
//! test here is one AND ([`State::may_protect`]).
//!
//! A player has protection by a rule change instead. Protection from everything and from each
//! opponent are read with the other changes to players
//! ([`crate::continuous::rule_change`]), and protection from a quality of the source, such as a
//! card type, is read here ([`player_protection_giver`]).
//!
//! Implements: CR 702.16a, CR 702.16b, CR 702.16f, CR 702.16n
//!
//! [CR 702.16]: https://yawgatog.com/resources/magic-rules/#R70216
//! [CR 702.16b]: https://yawgatog.com/resources/magic-rules/#R70216b
//! [CR 702.16c]: https://yawgatog.com/resources/magic-rules/#R70216c
//! [CR 702.16d]: https://yawgatog.com/resources/magic-rules/#R70216d
//! [CR 702.16e]: https://yawgatog.com/resources/magic-rules/#R70216e
//! [CR 702.16f]: https://yawgatog.com/resources/magic-rules/#R70216f
//! [`Replaces::PROTECTION`]: crate::replacement::event::Replaces::PROTECTION

mod lent;
mod mana_values;
mod quality;

use std::cell::OnceCell;

use vellum_card::{
    AbilityIx, Colors, FaceIx, Modification, Protection, SparedAuras, Subtype, Types, Words, Zone,
};

use crate::bitboard::Bitboard;
use crate::continuous::rule_change;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::damage::colorless;
use crate::state::{ObjectRef, State};
use crate::table::{Capability, GameTable};
use vellum_kernel::UnsignedNumber as _;
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::last_known::LastKnown;
use vellum_kernel::protection::{Protections, is_on_the_face};
use vellum_kernel::reference::Permanent;
use vellum_kernel::state::AbilityMask as _;
use vellum_kernel::trackers::Tracker;

pub(crate) use lent::{colors_lent_by, lent_by};
pub(crate) use mana_values::{mana_values_read, may_read_mana_values};
use quality::{Qualities, Reader};

/// Whether the object in `slot` is a permanent with protection from `source`
/// ([`protected_from`]): the question each part of protection but targeting asks of one
/// permanent. Damage from such a source is prevented ([`crate::replacement::damage`]), an Aura
/// or Equipment with its quality can't be attached ([`crate::actions::attach`]), and a creature
/// with its quality can't block it ([CR 702.16f]): "Attacking creatures with protection can’t be
/// blocked by creatures that have the stated quality."
///
/// [CR 702.16f]: https://yawgatog.com/resources/magic-rules/#R70216f
#[inline]
pub fn protected<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot, source: L::Slot) -> bool {
    s.may_protect() && protected_cold(s, t, slot, Source::object(source))
}

/// [`protected`] of the Aura or Equipment in `aura`, which is attached to the permanent in `slot`
/// already: an effect that gives protection and "doesn't remove" it leaves it there ([CR 702.16n]):
/// "This means that the specified Auras aren’t put into their owners’ graveyards as a state-based
/// action. If the creature has other instances of protection from the same quality, those
/// instances affect Auras as normal."
///
/// [CR 702.16n]: https://yawgatog.com/resources/magic-rules/#R70216n
#[inline]
pub(crate) fn removes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    aura: L::Slot,
) -> bool {
    s.may_protect()
        && protected_cold(
            s,
            t,
            slot,
            Source {
                stays: true,
                ..Source::object(aura)
            },
        )
}

/// [`protected`] of damage from `source`, which may have left since: what it was there is then
/// read from its last known information ([`State::last_known`]).
#[inline]
pub(crate) fn protected_from_damage<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    source: ObjectRef<L>,
) -> bool {
    s.may_protect() && protected_cold(s, t, slot, Source::damaging(s, t, source))
}

/// What a player's protection is asked about. Each part of the ability names its source in its
/// own way, and [`Source`] is read from it only once a protection that asks is found.
#[derive(Clone, Copy)]
pub(crate) enum Threat<L: Layout> {
    /// The source of damage, which may have left since.
    Damage(ObjectRef<L>),
    /// An Aura that is attached to the player, or would be.
    Aura(L::Slot),
    /// A spell or ability that targets the player.
    Choosing(Choosing<L>),
}

/// The spell or ability that is choosing targets.
#[derive(Clone, Copy)]
pub(crate) struct Choosing<L: Layout> {
    /// The source of the ability choosing.
    pub(crate) source: Option<ObjectRef<L>>,
    /// The spell choosing, which an ability has none of.
    pub(crate) spell: Option<L::Slot>,
    /// The face a spell not yet on the stack will be cast with, whose characteristics it is read
    /// with ([`Source`]).
    pub(crate) cast_face: Option<FaceIx>,
    /// The X tried for a spell that has not announced it yet, or that of a resolving one, which its
    /// mana value counts (see CR 202.3e).
    pub(crate) x: Option<u64>,
    /// The player who controls it.
    pub(crate) you: Seat,
}

/// The source protection is asked about: an object as it is, or a spell whose targets are being
/// chosen. Such a spell may not be on the stack yet (`casting`), and then `face` is the face it
/// will have there: a card in a hidden or face-down state, such as a foretold card face down in
/// exile, has no characteristics until it is turned face up to be cast (see [CR 708.2]):
/// "Face-down spells and face-down permanents have no characteristics other than those listed
/// by the ability or rules that allowed the spell or permanent to be face down." The face of a
/// card with several faces is the one being cast, not the one it shows in its zone.
///
/// [CR 708.2]: https://yawgatog.com/resources/magic-rules/#R7082
#[derive(Clone, Copy)]
struct Source<L: Layout> {
    slot: L::Slot,
    /// The object it is, where that may have left the slot since. `None` for one that is there.
    object: Option<ObjectRef<L>>,
    casting: bool,
    face: Option<FaceIx>,
    /// The X tried for a spell that has not announced it yet, or that of a resolving one, whose
    /// entry the stack no longer holds. None where the entry says it.
    x: Option<u64>,
    /// Who controls the spell or ability that is choosing targets. `None` where the source itself
    /// is asked about, which its own controller controls.
    player: Option<Seat>,
    /// Whether it is an Aura that is asked whether it stays attached ([`removes`]).
    stays: bool,
    /// Whether it is asked about as a source of damage that a static ability makes colorless
    /// ([`colorless::is_colorless`]).
    colorless: bool,
}

impl<L: Layout> Source<L> {
    fn object(slot: L::Slot) -> Self {
        Self {
            slot,
            object: None,
            casting: false,
            face: None,
            x: None,
            player: None,
            stays: false,
            colorless: false,
        }
    }

    /// The source of the ability that is choosing targets, or else the spell that is. `None`
    /// where there is no object to read, as for an emblem's ability.
    fn choosing(choosing: Choosing<L>) -> Option<Self> {
        let Choosing {
            source,
            spell,
            cast_face,
            x,
            you,
        } = choosing;
        match (source, spell) {
            (Some(object), _) => Some(Source {
                player: Some(you),
                ..Source::known(object)
            }),
            (None, Some(slot)) => Some(Source {
                casting: true,
                face: cast_face,
                x,
                player: Some(you),
                ..Source::object(slot)
            }),
            (None, None) => None,
        }
    }

    fn known(object: ObjectRef<L>) -> Self {
        Self {
            object: Some(object),
            ..Self::object(object.slot)
        }
    }

    /// The source of damage, for what protection prevents of it (see [CR 702.16e]).
    ///
    /// [CR 702.16e]: https://yawgatog.com/resources/magic-rules/#R70216e
    fn damaging(s: &State<L>, t: &GameTable, object: ObjectRef<L>) -> Self {
        Self {
            colorless: colorless::is_colorless(s, t, object),
            // What a resolving spell remembers of its X (`crate::stack::resolve`'s `spell_x`).
            x: (s.spell(object))
                .map(|_| s.x_of(object.slot).to_u64())
                .filter(|&x| x > 0),
            ..Self::known(object)
        }
    }

    /// Whether it is on the stack, or a spell about to go there.
    fn is_spell(self, s: &State<L>) -> bool {
        self.casting || s.object(self.slot).zone() == Zone::Stack
    }

    /// Whether it is a permanent with a counter of `kind` on it, or was one as it left (see
    /// [CR 608.2h]): "the effect uses the object's last known information."
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    fn is_permanent_with(self, s: &State<L>, kind: vellum_card::CounterKind) -> bool {
        let none = L::Count::default();
        if let Some(object) = self.object
            && !s.is_current(object)
        {
            return (s.last_known(object)).is_some_and(|known| known.counters.get(kind) != none);
        }
        !self.casting
            && s.permanent_at(self.slot).is_some()
            && s.counters_of(self.slot, kind) != none
    }

    /// Whether it is a permanent that is its controller's Ring-bearer (see [CR 701.54e]), or was
    /// one as it left (see [CR 608.2h]). A spell and a card elsewhere are none.
    ///
    /// [CR 701.54e]: https://yawgatog.com/resources/magic-rules/#R70154e
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    fn is_ring_bearer(self, s: &State<L>) -> bool {
        if let Some(object) = self.object
            && !s.is_current(object)
        {
            return (s.last_known(object))
                .is_some_and(vellum_kernel::last_known::LastKnown::was_ring_bearer);
        }
        !self.casting
            && self.face.is_none()
            && s.permanent_at(self.slot).is_some()
            && s.ring_bearer(s.controller(self.slot)) == Some(self.slot)
    }

    /// Whether it is a permanent that was cast this turn, or was one as it left. A spell never
    /// stays on the stack into another turn, so a permanent that was cast and entered this turn
    /// was cast this turn.
    fn is_permanent_cast_this_turn(self, s: &State<L>) -> bool {
        if let Some(object) = self.object
            && !s.is_current(object)
        {
            return s
                .last_known(object)
                .is_some_and(vellum_kernel::last_known::LastKnown::cast_this_turn);
        }
        !self.casting
            && s.permanent_at(self.slot).is_some()
            && s.was_cast_by_anyone(self.slot)
            && s.tracked(Tracker::EnteredThisTurn, self.slot)
    }

    fn is_equipment(self, s: &State<L>, t: &GameTable) -> bool {
        (t.subtypes().has(Subtype::Equipment)).of(s.subtypes_now(t, self.slot))
    }

    fn colors(self, s: &State<L>, t: &GameTable) -> Colors {
        match self.face {
            _ if self.colorless => Colors::NONE,
            Some(face) => s.spell_characteristics(t, self.slot, face).colors,
            None => s.colors(t, self.slot),
        }
    }

    fn types(self, s: &State<L>, t: &GameTable) -> Types {
        match self.face {
            Some(face) => s.spell_characteristics(t, self.slot, face).types,
            None => s.types(t, self.slot),
        }
    }
}

/// [`protected`] once an effect gives protection, out of line.
#[cold]
#[inline(never)]
fn protected_cold<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    source: Source<L>,
) -> bool {
    s.permanent_at(slot)
        .is_some_and(|permanent| protected_from(s, t, permanent, source))
}

/// Whether `permanent` has protection from `source`: from one of the colors `source` has, or
/// from another quality of it ([CR 702.16a]): "This quality is usually a color (as in
/// “protection from black”) but can be any characteristic value or information." A source
/// on the battlefield has the colors of its layer results, and a spell or a card elsewhere
/// those of its face ([`State::colors`]), or of the face it is being cast with ([`Source`]).
///
/// [CR 702.16a]: https://yawgatog.com/resources/magic-rules/#R70216a
#[inline]
fn protected_from<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    permanent: Permanent<L>,
    source: Source<L>,
) -> bool {
    let protection = s.protection(permanent);
    (protection.colors() != Colors::NONE && protection.colors().intersects(source.colors(s, t)))
        || (t.can(Capability::ClassProtection)
            && ((protection.types() != Types::NONE
                && protection.types().intersects(source.types(s, t)))
                || (protection.from_colorless() && source.colors(s, t) == Colors::NONE)
                || protected_by_quality(s, t, permanent, source)))
}

/// Whether `permanent` has protection from a quality of `source` that the layer results have no
/// bit for ([`any_quality`]).
#[cold]
#[inline(never)]
fn protected_by_quality<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    permanent: Permanent<L>,
    source: Source<L>,
) -> bool {
    let qualities = OnceCell::new();
    any_quality(s, t, permanent, |given| {
        let spared = source.stays
            && match given.spared {
                None => false,
                Some(SparedAuras::All) => !source.is_equipment(s, t),
                Some(SparedAuras::This) => given.giver == Some(source.slot),
                Some(SparedAuras::Yours) => s.controller(source.slot) == given.reader.you,
            };
        !spared
            && qualities
                .get_or_init(|| Qualities::of(s, t, source))
                .are_in(s, t, given.from, &given.reader)
    })
}

/// One protection of a permanent, and who reads its words.
struct Given<L: Layout> {
    from: Protection,
    spared: Option<SparedAuras>,
    giver: Option<L::Slot>,
    reader: Reader<L>,
}

/// Whether `accepts` takes one of the protections of `face` that the layer results have no bit for
/// ([`Protections::from_filter`]), skipping any ability `has_ability` reports lost.
fn any_face_quality<L: Layout>(
    face: &vellum_card::Face,
    has_ability: impl Fn(AbilityIx) -> bool,
    reader: impl Fn() -> Reader<L>,
    giver: Option<L::Slot>,
    accepts: impl Fn(&Given<L>) -> bool,
) -> bool {
    (face.abilities.iter().enumerate()).any(|(i, ability)| {
        let Some(spec) = ability.layer().filter(|spec| is_on_the_face(spec)) else {
            return false;
        };
        let own = u8::try_from(i).is_ok_and(|i| has_ability(AbilityIx::new(i)));
        own && spec.modifications.iter().any(|m| {
            let Modification::AddProtection(from) = m else {
                return false;
            };
            if let Protection::From(filter) = from
                && Protections::from_filter(filter).is_some()
            {
                return false;
            }
            if matches!(from, Protection::ColorWords(_) | Protection::ChosenColor) {
                return false;
            }
            let (from, spared) = from.sparing();
            accepts(&Given {
                from,
                spared,
                giver,
                reader: reader(),
            })
        })
    })
}

/// Whether a permanent that has left the battlefield, as `row` says it last existed, had
/// protection from the Aura in `aura` through a quality that `row.derived.protection` has no bit
/// for ([`any_quality`]), read from the abilities of `row.copiable`'s face.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "the quality of a protection is read from the face whose ability gives it"
)]
pub(crate) fn departed_protected_from<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    row: &LastKnown<L>,
    aura: L::Slot,
) -> bool {
    if !t.can(Capability::ClassProtection) {
        return false;
    }
    let face = row.copiable.face(t);
    let lost = { row.derived.lost };
    let qualities = OnceCell::new();
    let source = Source::object(aura);
    any_face_quality(
        face,
        |i| !lost.contains(i),
        || Reader {
            you: row.derived.controller,
            words: Words::NONE,
            settled: None,
            on: None,
            except: Colors::NONE,
            giver: None,
        },
        None,
        |given| {
            qualities
                .get_or_init(|| Qualities::of(s, t, source))
                .are_in(s, t, given.from, &given.reader)
        },
    )
}

/// Whether `accepts` takes one of the protections of `permanent` that the layer results have no
/// bit for ([`Protections::from_filter`]): those of the static abilities of its own face that
/// always give it protection and that it has not lost ([`State::has_ability`]), and those of the
/// rows of the table of grants that it has ([`State::protection_rows`]).
#[allow(
    clippy::disallowed_methods,
    reason = "the quality of a protection is read from the face whose ability gives it"
)]
fn any_quality<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    permanent: Permanent<L>,
    accepts: impl Fn(&Given<L>) -> bool,
) -> bool {
    let slot = permanent.slot();
    let face = s.copiable(slot).face(t);
    let printed = any_face_quality(
        face,
        |i| s.has_ability(slot, i),
        || Reader {
            you: s.controller(slot),
            words: s.words_of(slot),
            settled: None,
            on: Some(slot),
            except: s.lost_protection(t, slot, None),
            giver: Some(slot),
        },
        Some(slot),
        &accepts,
    );
    printed
        || s.protection_rows(t, slot).any(|row| {
            accepts(&Given {
                from: row.from,
                spared: row.spared,
                giver: row.giver,
                reader: Reader {
                    you: row.you,
                    words: row.words,
                    settled: row.chosen,
                    on: Some(slot),
                    except: row.except,
                    giver: row.giver,
                },
            })
        })
}

/// `objects` without the permanents that have protection from what is choosing targets
/// ([CR 702.16b]): "A permanent or player with protection can’t be targeted by spells with the
/// stated quality and can’t be targeted by abilities from a source with the stated quality."
///
/// [CR 702.16b]: https://yawgatog.com/resources/magic-rules/#R70216b
#[inline]
pub(crate) fn targetable_by<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    objects: Bitboard<L::Slot>,
    choosing: Choosing<L>,
) -> Bitboard<L::Slot> {
    if !s.may_protect() {
        return objects;
    }
    match Source::choosing(choosing) {
        Some(from) => unprotected(s, t, objects, from),
        None => unprotected_from_player(s, t, objects, choosing.you),
    }
}

/// [`targetable_by`] while an effect gives protection, out of line.
#[cold]
#[inline(never)]
fn unprotected<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    objects: Bitboard<L::Slot>,
    source: Source<L>,
) -> Bitboard<L::Slot> {
    objects.filter(|slot| !protected_cold(s, t, slot, source))
}

/// `objects` without the permanents that have protection from a spell or ability of `you` that has
/// no object of its own to read a quality from ([`quality::is_from_player`]).
#[cold]
#[inline(never)]
fn unprotected_from_player<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    objects: Bitboard<L::Slot>,
    you: Seat,
) -> Bitboard<L::Slot> {
    if !t.can(Capability::ClassProtection) {
        return objects;
    }
    objects.filter(|slot| {
        !s.permanent_at(slot).is_some_and(|permanent| {
            any_quality(s, t, permanent, |given| {
                quality::is_from_player(s, given.from, you, &given.reader)
            })
        })
    })
}

/// What gives `player` protection from a quality of `threat`: the permanent whose static ability
/// does, or else (as the error) the card of the resolved effect that does (see [CR 702.16a]): "If the quality is a card type, subtype, or supertype, the ability
/// applies to sources that are permanents with that card type, subtype, or supertype and to any
/// sources not on the battlefield that are of that card type, subtype, or supertype." Such a
/// player can't be targeted by those sources ([CR 702.16b]) or enchanted by those Auras (see
/// [CR 702.16c]), and their damage to the player is prevented (see [CR 702.16e]). The words of
/// the protection are read by the permanent that gives it, so "the chosen card type" is the one
/// it chose. A resolved effect gives protection from the colors or the player it settled as
/// it began.
///
/// [CR 702.16a]: https://yawgatog.com/resources/magic-rules/#R70216a
/// [CR 702.16b]: https://yawgatog.com/resources/magic-rules/#R70216b
/// [CR 702.16c]: https://yawgatog.com/resources/magic-rules/#R70216c
/// [CR 702.16e]: https://yawgatog.com/resources/magic-rules/#R70216e
#[cold]
#[inline(never)]
pub(crate) fn player_protection_giver<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    threat: Threat<L>,
) -> Option<Result<L::Slot, L::Card>> {
    // Who controls a spell or ability that has no object to read a quality from.
    let mut chooser = None;
    let source = match threat {
        Threat::Damage(object) => Some(Source::damaging(s, t, object)),
        Threat::Aura(slot) => Some(Source::object(slot)),
        Threat::Choosing(choosing) => {
            chooser = Some(choosing.you);
            Source::choosing(choosing)
        }
    };
    let qualities = OnceCell::new();
    let is_from = |from: Protection, reader: &Reader<L>| match source {
        Some(source) => qualities
            .get_or_init(|| Qualities::of(s, t, source))
            .are_in(s, t, from, reader),
        None => chooser.is_some_and(|by| quality::is_from_player(s, from, by, reader)),
    };
    let permanent = rule_change::player_protection_maker(s, t, player, |giver, you, from| {
        let reader = Reader {
            you,
            words: s.words_of(giver),
            settled: None,
            on: None,
            except: Colors::NONE,
            giver: Some(giver),
        };
        is_from(from, &reader)
    });
    if let Some(giver) = permanent {
        return Some(Ok(giver));
    }
    let (card, _) = rule_change::started_protections(s, t, player).find(|&(_, settled)| {
        let reader = Reader {
            you: player,
            words: Words::default(),
            settled: Some(settled),
            on: None,
            except: Colors::NONE,
            giver: None,
        };
        let from = if let ChosenValue::Player(_) = settled {
            Protection::CHOSEN_PLAYER
        } else {
            Protection::ChosenColor
        };
        is_from(from, &reader)
    })?;
    Some(Err(card))
}
