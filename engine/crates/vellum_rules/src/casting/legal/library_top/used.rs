//! The permission that a cast from the top of a library uses, of those its parent module finds: what
//! the spell takes from it, and the choice between several for one cast each turn.
//!
//! Implements: none. Uses the rule changes that permit a cast (see CR 601.3).

use vellum_card::{Castings, FaceIx, Filter, Governed, Keywords, Modification, Types, Words};
use vellum_kernel::effects::Resolved;
use vellum_kernel::reference::Spell;

use super::{OfMakers, accepts, all_linked_types, has_a_chosen_type, linked_types, permission};
use crate::continuous::rule_change;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::stack::trigger;
use crate::state::{AbilityKey, Duration, LayerChange, RuleId, RuleKind, State, Zone};
use crate::table::GameTable;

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

/// The unused permission of one permanent for one cast each turn, which accepts the spell being cast.
struct Once<L: Layout> {
    id: RuleId,
    maker: L::Slot,
    /// What its use is kept under ([`State::mark_ability_used`]).
    ability: AbilityKey<L>,
    spells: Filter,
    /// The card types of the cards exiled with the permanent, if the permission reads them.
    linked: Types,
    /// Whether an ability of the permanent triggers on the use.
    triggers: bool,
}

impl<L: Layout> Once<L> {
    /// Whether using either leaves the player the same for the rest of the turn: both accept the
    /// same cards, and no ability tells their uses apart.
    fn is_like(&self, t: &GameTable, other: &Self) -> bool {
        let plays_lands = |id| {
            matches!(
                t.rule(id).what,
                Governed::PlayFromLibraryTopOnceEachTurn { .. }
            )
        };
        let same_words = self.id == other.id
            || !self.triggers
                && self.spells == other.spells
                && plays_lands(self.id) == plays_lands(other.id);
        same_words && self.linked == other.linked && self.triggers == other.triggers
    }
}

/// The permissions a cast from the top of a library may use.
struct Found<L: Layout> {
    /// What the spell takes from a permission without a limit, if it relies on one.
    relied: Relied<L>,
    /// Those for one cast each turn that the cast may use up.
    once: Vec<Once<L>>,
}

/// The permissions that let `player` cast `face` of the card in `slot`, on top of their library, for
/// its costs. One that lets them cast it from there any number of times is used before one for each
/// turn, unless a linked ability triggers on the use of the latter, as "When you do, create a Food
/// token" does. Among those without a limit, one that gives the spell haste
/// ([`Governed::CastFromLibraryTopWithHaste`]) is used before all others, and then one with a linked
/// ability that triggers on the cast ([`trigger::played_this_way`]).
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
fn find<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
) -> Found<L> {
    let mut found = Found {
        relied: Relied::default(),
        once: Vec::new(),
    };
    if super::super::their_library::permission(s, t, player, slot).is_some() {
        // An effect that lets them play it from there any number of times is used before these.
        return found;
    }
    let face = s.copiable(slot).turned(t, face).face(t);
    let last = if face.cost.x > 0 { u8::MAX } else { 0 };
    let in_force = rule_change::permissions(s, t, player, RuleKind::CastFromLibraryTop);
    let mut unlimited = false;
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
        if once {
            // Each permanent accepts only what shares a type with the cards exiled with itself.
            for (maker, ability) in rule_change::unused_library_makers(s, t, player, id) {
                let linked = linked_types(s, t, maker, player, spells);
                if accepted(linked) {
                    found.once.push(Once {
                        id,
                        maker,
                        ability,
                        spells,
                        linked,
                        triggers: trigger::triggers_this_way(s, t, maker),
                    });
                }
            }
        } else if accepted(all_linked_types(s, t, player, id, spells, true)) {
            // An effect may have started it, with no permanent that makes it.
            if matches!(t.rule(id).what, Governed::CastFromLibraryTopWithHaste(_)) {
                // With no permanent that makes it, the card being cast stands for the effect.
                let maker = rule_change::library_makers(s, t, player, id).next();
                let source = maker.unwrap_or(slot);
                return Found {
                    relied: Relied {
                        haste_from: Some(s.definition(source).record(t).0),
                        maker: None,
                    },
                    once: Vec::new(),
                };
            }
            unlimited = true;
            if found.relied.maker.is_none() && trigger::hears_plays(t) {
                found.relied.maker = rule_change::library_makers(s, t, player, id)
                    .find(|&maker| trigger::triggers_this_way(s, t, maker));
            }
        }
    }
    if unlimited {
        found.once.retain(|once| once.triggers);
    }
    found
}

/// Whether the cast of `face` of the card in `slot` for `costs` relies on a permission to cast spells
/// from the top of a library that takes nothing for it: no effect on the card itself permits it, and
/// it is for neither life, a counter nor another added cost.
pub(in crate::casting) fn relies_on_library_top<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    (slot, face): (L::Slot, FaceIx),
    costs: Castings,
) -> bool {
    use crate::casting::{exiled, life_for_mana, start};
    // A permission on the card that asks for life allows only that cast.
    let permitted = || {
        start::permission(s, t, player, slot, face)
            .is_some_and(|p| !p.terms.is_for_life() || costs.is_free())
    };
    s.object(slot).zone() == Zone::Library
        && costs.added_way().is_none()
        && !permitted()
        && !life_for_mana::chosen(s, t, player, slot, face, costs)
        && exiled::counters_of_cast(s, t, player, slot, face, costs).is_none()
}

/// One permanent for each kind of permission for one cast each turn that `player` may use to cast
/// `face` of the card in `slot`, on top of their library, for `costs`. The player chooses between
/// them (see [CR 601.3]): "A player can begin to cast a spell only if a rule or effect allows that
/// player to cast it". Two that leave the same for the rest of the turn are one kind
/// ([`Once::is_like`]).
///
/// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
#[cold]
#[inline(never)]
pub(in crate::casting) fn library_permitters<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    (slot, face): (L::Slot, FaceIx),
    costs: Castings,
) -> Vec<L::Slot> {
    let mut kinds: Vec<Once<L>> = Vec::new();
    for once in find(s, t, player, slot, face).once {
        if !kinds.iter().any(|kind| kind.is_like(t, &once)) {
            kinds.push(once);
        }
    }
    if kinds.len() > 1 && !relies_on_library_top(s, t, player, (slot, face), costs) {
        return Vec::new();
    }
    kinds.into_iter().map(|kind| kind.maker).collect()
}

/// Uses up the permission for one spell each turn that `player` begins to cast `face` of the card
/// in `slot`, still on top of their library, for its costs: that of the permanent they `chose`, if
/// they were asked ([`library_permitters`]). It is used before the card moves, because paying may
/// change the spell's power or remove the permanent that permits the cast. What [`begin_under`]
/// needs of the permission is returned.
#[cold]
#[inline(never)]
pub(in crate::casting) fn use_library_permission<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    (slot, face): (L::Slot, FaceIx),
    chose: Option<L::Slot>,
) -> Result<Relied<L>, Full> {
    let Found { mut relied, once } = find(s, t, player, slot, face);
    let used = (once.iter())
        .find(|once| Some(once.maker) == chose)
        .or_else(|| once.first());
    if let Some(used) = used {
        s.mark_ability_used(used.maker, used.ability)?;
        relied.maker = Some(used.maker);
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
