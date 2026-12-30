//! Shroud, protection, hexproof and a spell's own limit on its targets while choosing or
//! rechecking targets.
//!
//! Implements: none. Filters targets under the rules declared by the parent module.

use vellum_card::{Colors, FaceIx, Keywords, Subtype, TargetSpec, Types};

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::continuous::rule_change::{self, Targeting};
use crate::filter::Evaluate;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::protection::{self, Threat};
use crate::state::{Casting, ObjectRef, RuleKind, StackEntry, StackItem, State, Zone};
use crate::table::{Capability, GameTable};

use super::super::timing::needs_flash_target;
use super::{Chooser, Itself, SpellPreview, player_matches};

/// Removes permanents with protection from the source (see CR 702.16b), with shroud
/// ([CR 702.18a]): “This permanent or player can’t be the target of spells or abilities.”, and
/// with hexproof when `you`, who control the spell or ability, are an opponent of the
/// permanent's controller ([CR 702.11b]): "“Hexproof” on a permanent means “This permanent
/// can’t be the target of spells or abilities your opponents control.”"
///
/// For a variant that names a quality, a color, "monocolored" or "instants" ([CR 702.11d]):
/// "This permanent can’t be the target of [quality] spells your opponents control or abilities
/// your opponents control from [quality] sources." In "hexproof from activated and triggered
/// abilities" the quality is that of being an ability: an opponent's spells, Auras included, may
/// target the permanent, and so may a copy of a spell, but no ability of an opponent or copy of
/// one may ([CR 702.11d]): "A “hexproof from [quality]” ability is a hexproof ability."
/// Shroud and ordinary hexproof apply even when the source is unavailable. An effect may let `you`
/// ignore hexproof ([`rule_change::ignores_hexproof`]) or the shroud of one permanent
/// ([`rule_change::ignores_shroud`]), but not protection. No Aura spell can target a permanent that
/// can't be enchanted ([`rule_change::cant_be_enchanted`]).
///
/// [CR 702.11d]: https://yawgatog.com/resources/magic-rules/#R70211d
/// [CR 702.11b]: https://yawgatog.com/resources/magic-rules/#R70211b
/// [CR 702.18a]: https://yawgatog.com/resources/magic-rules/#R70218a
#[cold]
#[inline(never)]
pub(super) fn targetable_objects<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    objects: Bitboard<L::Slot>,
    source: Option<ObjectRef<L>>,
    itself: Itself<L>,
    you: Seat,
) -> Bitboard<L::Slot> {
    let cast_face = cast_face(&itself);
    let objects = if t.can(Capability::LimitsCastTargets) {
        let objects = as_cast(s, t, objects, itself, you);
        if !t.rules_of(RuleKind::CantBeEnchanted).is_empty() && is_aura_spell(s, t, &itself) {
            objects.filter(|slot| !rule_change::cant_be_enchanted(s, t, slot))
        } else {
            objects
        }
    } else {
        objects
    };
    let objects = protection::targetable_by(s, t, objects, source, itself.spell, cast_face, you);
    let shroud = t.can(Capability::Shroud);
    let hexproof = t.can(Capability::Hexproof);
    if !shroud && !hexproof {
        return objects;
    }
    objects.filter(|slot| {
        if s.permanent_at(slot).is_none() {
            return true;
        }
        let keywords = s.derived(slot).keywords;
        if !keywords.contains(Keywords::SHROUD)
            && !keywords.contains(Keywords::HEXPROOF)
            && !keywords.hexproof_from_quality()
            && !keywords.contains(Keywords::UNTARGETABLE_BY_NONGREEN)
        {
            return true;
        }
        if shroud
            && keywords.contains(Keywords::SHROUD)
            && !rule_change::ignores_shroud(s, t, slot, you)
        {
            return false;
        }
        if !hexproof || !s.opponents_of(s.controller(slot)).contains(you) {
            return true;
        }
        // "Can't be the target of nongreen spells your opponents control or abilities from
        // nongreen sources your opponents control" is no hexproof ability, so nothing that
        // ignores hexproof ignores it.
        if keywords.contains(Keywords::UNTARGETABLE_BY_NONGREEN)
            && !source_colors(s, t, source, itself).contains(Colors::GREEN)
        {
            return false;
        }
        !(keywords.contains(Keywords::HEXPROOF)
            || keywords.hexproof_from_quality() && quality_refuses(s, t, source, &itself, keywords))
            || rule_change::ignores_hexproof(s, t, slot, you)
    })
}

/// Removes what the spell being cast says it can't target as it is cast
/// ([`vellum_card::Governed::CantTargetWhenCasting`], see CR 601.2c). A copy of a spell and a
/// spell whose target an effect changes are not being cast, and neither is one that resolves, so
/// they choose or keep any other legal target. Also what doesn't give the spell the flash it needs to
/// be cast now ([`vellum_card::Face::flash_if_targeting`]).
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
fn as_cast<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    objects: Bitboard<L::Slot>,
    itself: Itself<L>,
    you: Seat,
) -> Bitboard<L::Slot> {
    let being_cast = itself.on_stack || matches!(itself.preview, Some(SpellPreview::Cast(_)));
    let (Some(spell), Some((face, _)), true) = (itself.spell, itself.cast, being_cast) else {
        return objects;
    };
    let face = s.copiable(spell).turned(t, face).face(t);
    let words = s.words_as_spell(spell);
    let objects = match face.flash_if_targeting() {
        Some(needed) if itself.flash_target => {
            objects.filter(|slot| needed.matches(s, t, slot, you, &words))
        }
        Some(_) | None => objects,
    };
    face.cant_target_when_casting()
        .fold(objects, |left, refused| {
            left.filter(|slot| !refused.matches(s, t, slot, you, &words))
        })
}

/// Whether the spell `entry` that `c` casts must have a target that gives it flash
/// ([`needs_flash_target`]). One cast as another spell or ability resolves needs no flash (see
/// CR 608.2g). One test in a game with no limit on what a spell targets as it is cast.
#[inline]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
pub(super) fn announces_for_flash<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
) -> bool {
    if !t.can(Capability::LimitsCastTargets) || c.resolving() {
        return false;
    }
    let StackItem::Spell { object, face, .. } = entry.item else {
        return false;
    };
    let face = s.copiable(object.slot).turned(t, face).face(t);
    needs_flash_target(s, t, entry.controller(), object.slot, face, 1)
}

/// Whether a "hexproof from [quality]" in `keywords` refuses the spell or ability that is
/// choosing targets. Out of line, so that the filter above stays small for the permanents
/// that have no such keyword.
#[cold]
#[inline(never)]
fn quality_refuses<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: Option<ObjectRef<L>>,
    itself: &Itself<L>,
    keywords: Keywords,
) -> bool {
    // An ability is refused for being one, whatever its source and whether it is known.
    if keywords.contains(Keywords::HEXPROOF_FROM_ABILITIES) && itself.is_ability() {
        return true;
    }
    let (colors, types) = source_qualities(s, t, source, *itself);
    keywords.hexproof_from_source(colors, types)
}

/// Whether an Aura spell chooses or checks these targets: the one being cast, by the subtypes that its
/// face has on the stack, one on the stack, or a copy of one. Of a copy only the card types are known
/// here, and an enchantment spell with a target is an Aura spell (see CR 303.4a).
#[cold]
#[inline(never)]
fn is_aura_spell<L: Layout>(s: &State<L>, t: &GameTable, itself: &Itself<L>) -> bool {
    let subtypes = match (itself.preview, itself.spell) {
        (Some(SpellPreview::Copy(qualities)), _) => {
            return qualities.is_some_and(|(_, types)| types.contains(Types::ENCHANTMENT));
        }
        (Some(SpellPreview::Cast(face)), Some(slot)) => {
            s.spell_characteristics(t, slot, face).subtypes
        }
        (_, Some(slot)) => s.subtypes_now(t, slot),
        (_, None) => return false,
    };
    t.subtypes().has(Subtype::Aura).of(subtypes)
}

/// The face a spell not yet on the stack will be cast with.
fn cast_face<L: Layout>(itself: &Itself<L>) -> Option<FaceIx> {
    match itself.preview {
        Some(SpellPreview::Cast(face)) => Some(face),
        Some(SpellPreview::Copy(_)) | None => None,
    }
}

/// The spell or ability that is choosing targets, for a player's protection.
fn threat<L: Layout>(source: Option<ObjectRef<L>>, itself: &Itself<L>, you: Seat) -> Threat<L> {
    Threat::Choosing {
        source,
        spell: itself.spell,
        cast_face: cast_face(itself),
        you,
    }
}

/// The players the target spec and their rules let the spell or ability target.
#[inline]
pub(super) fn targetable_players<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spec: &TargetSpec,
    you: Seat,
    itself: Itself<L>,
    source: Option<ObjectRef<L>>,
) -> PlayerSet {
    let players = s
        .players()
        .filter(|p| player_matches(s, t, source, spec, p, you, itself.carried));
    // "As you activate this ability": asked only here, where targets are chosen.
    let players = match spec.only_as_chosen {
        Some(condition) => players.filter(|that| {
            source.is_some_and(|source| {
                crate::interpret::holds_about(s, t, source.slot, you, that, condition)
            })
        }),
        None => players,
    };
    let threat = threat(source, &itself, you);
    rule_change::filter_player_targets(s, t, players, you, threat, || {
        source_colors(s, t, source, itself)
    })
}

/// Whether the target spec accepts this player and their rules permit the target.
#[inline]
pub(super) fn player_targetable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spec: &TargetSpec,
    player: Seat,
    you: Seat,
    itself: Itself<L>,
    source: Option<ObjectRef<L>>,
) -> bool {
    (itself.chooser == Chooser::Triggered || !rule_change::cant_target_on_battlefield(s, t, you))
        && player_matches(s, t, source, spec, player, you, itself.carried)
        && !rule_change::player_targeting_blocked(
            s,
            t,
            player,
            you,
            threat(source, &itself, you),
            || source_colors(s, t, source, itself),
        )
}

/// The colors of the spell or ability's source ([`source_qualities`]).
fn source_colors<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: Option<ObjectRef<L>>,
    itself: Itself<L>,
) -> Colors {
    source_qualities(s, t, source, itself).0
}

/// Whether an ability is choosing targets, and the colors and card types of its source or of the
/// spell or the copy of one that is ([`source_qualities`]).
pub(super) fn targeting<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: Option<ObjectRef<L>>,
    itself: Itself<L>,
) -> Targeting {
    let (colors, types) = source_qualities(s, t, source, itself);
    Targeting {
        ability: itself.is_ability(),
        colors,
        types,
        source_controller: source_controller(s, source),
    }
}

/// Who controls the ability's source, or last controlled it where it was (see [CR 608.2b]), if
/// that is known. The player who controls the ability may be another one by then.
///
/// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
#[cold]
#[inline(never)]
fn source_controller<L: Layout>(s: &State<L>, source: Option<ObjectRef<L>>) -> Option<Seat> {
    let source = source?;
    let object = s.object(source.slot);
    if s.is_current(source) && object.zone() != Zone::Nowhere && !object.is_phased_out() {
        s.controller_or_owner(source.slot)
    } else {
        s.last_known(source).map(|row| row.derived.controller)
    }
}

/// Reads the colors and card types of the ability's source in its original zone, or as it
/// last was there (see [CR 608.2b]): "If the source of an ability has left the zone it was in, its
/// last known information is used during this process." A spell is read on the stack
/// or by the characteristics that its chosen face would have there (see CR 709.3b).
///
/// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
#[cold]
#[inline(never)]
fn source_qualities<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: Option<ObjectRef<L>>,
    itself: Itself<L>,
) -> (Colors, Types) {
    if let Some(source) = source {
        let object = s.object(source.slot);
        return if s.is_current(source) && object.zone() != Zone::Nowhere && !object.is_phased_out()
        {
            (s.colors(t, source.slot), s.types(t, source.slot))
        } else {
            s.last_known(source)
                .map_or((Colors::NONE, Types::NONE), |row| {
                    (row.derived.colors, row.derived.types)
                })
        };
    }
    match (itself.preview, itself.spell) {
        (Some(SpellPreview::Copy(qualities)), _) => {
            qualities.unwrap_or((Colors::NONE, Types::NONE))
        }
        (Some(SpellPreview::Cast(face)), Some(slot)) => {
            let spell = s.spell_characteristics(t, slot, face);
            (spell.colors, spell.types)
        }
        (_, Some(spell)) => (s.colors(t, spell), s.types(t, spell)),
        (_, None) => (Colors::NONE, Types::NONE),
    }
}
