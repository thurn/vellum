//! Opponent-controlled rule restrictions: search prevention, discard/sacrifice prevention, and
//! restrictions on targeting battlefield permanents and graveyard cards, by who controls the spell
//! or ability or by the colors and card types of its source.
//!
//! Implements: none. Reads rule changes for opponent search, discard, sacrifice, and targeting.

use vellum_card::{Colors, Filter, Governed, Objects, Types};

use super::{GameTable, Layout, RuleKind, Rules, Seat, State, makers};
use crate::bitboard::Bitboard;
use crate::card::Words;
use crate::filter::{self, Evaluate};
use crate::query::Copiable;
use crate::table::Capability;
use vellum_kernel::subtypes::GameSubtypes;

/// Whether spells and abilities `controller` controls can't cause `controller` to search their
/// library (see [CR 101.2], see [CR 701.23]). One test while no card of the game says it.
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
/// [CR 701.23]: https://yawgatog.com/resources/magic-rules/#R70123
#[inline]
pub(crate) fn cant_search_own_library<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    controller: Seat,
) -> bool {
    let of_kind = t.rules_of(RuleKind::CantSearchLibraryByOpponents);
    !of_kind.is_empty() && has_rule(s, of_kind, controller)
}

/// Whether spells and abilities `source_controller` controls can't cause `affected` to
/// sacrifice permanents (see [CR 101.2], see [CR 701.21]). Does not apply to costs, `affected`'s
/// own spells or abilities, or state-based actions. One test while no card of the game says it.
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
/// [CR 701.21]: https://yawgatog.com/resources/magic-rules/#R70121
#[inline]
pub(crate) fn cant_cause_sacrifice<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    affected: Seat,
    source_controller: Seat,
) -> bool {
    let of_kind = t.rules_of(RuleKind::CantCauseDiscardOrSacrifice);
    !of_kind.is_empty()
        && s.opponents_of(affected).contains(source_controller)
        && has_rule(s, of_kind, affected)
}

/// Whether spells and abilities `source_controller` controls can't cause `affected` to discard
/// cards (see [CR 101.2], see [CR 701.9]): as [`cant_cause_sacrifice`], but a rule about
/// sacrifices alone ([`Governed::CantCauseSacrifice`]) stops no discard. Nor does it apply to
/// cleanup discards.
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
/// [CR 701.9]: https://yawgatog.com/resources/magic-rules/#R7019
#[inline]
pub(crate) fn cant_cause_discard<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    affected: Seat,
    source_controller: Seat,
) -> bool {
    cant_cause_sacrifice(s, t, affected, source_controller) && says_discard(s, t, affected)
}

#[cold]
#[inline(never)]
fn says_discard<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    let of_kind = t.rules_of(RuleKind::CantCauseDiscardOrSacrifice);
    (s.rules_for(player).common(of_kind).iter())
        .any(|id| matches!(t.rule(id).what, Governed::CantCauseDiscardOrSacrifice))
}

/// What a rule about what can't be targeted reads of a spell, or of the source of an ability.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Qualities {
    pub(crate) colors: Colors,
    pub(crate) types: Types,
    pub(crate) subtypes: GameSubtypes,
}

impl Qualities {
    /// Those of a copy of the spell with the copiable values `what`, before it has an object of its
    /// own.
    pub(crate) fn copied<L: Layout>(what: Copiable<L>, t: &GameTable) -> Self {
        Self {
            colors: what.colors(t),
            types: what.types(t),
            subtypes: what.subtypes(t),
        }
    }
}

/// What is choosing or checking targets, as a rule about what can't be targeted asks of it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Targeting {
    /// Whether it is an ability, not a spell or a copy of one.
    pub(crate) ability: bool,
    /// Those of the spell, or of the source of the ability.
    pub(crate) qualities: Qualities,
    /// Who controls the source of the ability, where that is known.
    pub(crate) source_controller: Option<Seat>,
}

/// Removes battlefield permanents and graveyard cards that the spell or ability `you` control
/// can't target because of a [`Governed::CantBeTargetedByOpponents`] or a
/// [`Governed::TargetedBySource`] rule, if it is an ability a
/// [`Governed::CantTargetWithAbilities`], a [`Governed::CantBeTargetedByOpponentsAbilities`] or a
/// [`Governed::CantBeTargetedByAbilities`] rule, or if it is a spell a
/// [`Governed::CantBeTargetedByOpponentsSpells`] or a [`Governed::CantBeTargetedBySpells`] rule.
/// `source` gives the [`Qualities`] of the spell or of the ability's source (see [CR 101.2], see [CR 115.1]). Targets are
/// chosen, changed and checked again through this, so a permanent that comes under such a rule
/// is an illegal target from then on (see [CR 608.2b]). Not hexproof, so effects that ignore
/// hexproof do not bypass it. One test while no card of the game says one.
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
/// [CR 115.1]: https://yawgatog.com/resources/magic-rules/#R1151
/// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
#[inline]
pub(crate) fn without_untargetable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    objects: Bitboard<L::Slot>,
    you: Seat,
    source: &dyn Fn() -> Targeting,
    only: &dyn Fn(&Filter) -> bool,
) -> Bitboard<L::Slot> {
    if t.rules_of(RuleKind::CantBeTargeted).is_empty() || objects.is_empty() {
        return objects;
    }
    filter_untargetable(s, t, objects, you, source, only)
}

/// Whether a rule of the game may ask for the [`Qualities`] of a copy of a spell as its
/// targets are chosen: hexproof from a quality,
/// [`Governed::CantBeTargetedByOpponentsSpells`], [`Governed::TargetedBySource`] or
/// [`Governed::BecomeEnchanted`], which stops an Aura spell.
#[inline]
pub(crate) fn asks_what_targets(t: &GameTable) -> bool {
    t.can(Capability::Hexproof)
        || !(t.rules_of(RuleKind::CantBeTargeted))
            .union(t.rules_of(RuleKind::CantBeEnchanted))
            .is_empty()
}

#[cold]
#[inline(never)]
fn has_rule<L: Layout>(s: &State<L>, of_kind: Rules, player: Seat) -> bool {
    !s.rules_for(player).common(of_kind).is_empty()
}

#[cold]
#[inline(never)]
fn filter_untargetable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    mut objects: Bitboard<L::Slot>,
    you: Seat,
    source: &dyn Fn() -> Targeting,
    only: &dyn Fn(&Filter) -> bool,
) -> Bitboard<L::Slot> {
    let by = source();
    let Targeting {
        ability,
        qualities,
        source_controller,
    } = by;
    for (maker, id, controller) in makers(s, t, RuleKind::CantBeTargeted) {
        let rule = t.rule(id);
        let words = s.words_of(maker);
        let accepts = |filter| accepts_source(t, filter, qualities, &words);
        let (spec, stopped) = if let Governed::CantTargetWithAbilities(spec) = rule.what {
            let stopped = ability && filter::is_for(&rule.players, you, controller);
            (spec, stopped)
        } else if let Governed::CantBeTargetedByOpponents(spec) = rule.what {
            (spec, s.opponents_of(controller).contains(you))
        } else if let Governed::CantBeTargetedByOpponentsSpells { objects, spells } = rule.what {
            let stopped = !ability && s.opponents_of(controller).contains(you) && accepts(spells);
            (objects, stopped)
        } else if let Governed::CantBeTargetedByOpponentsAbilities { objects, sources } = rule.what
        {
            let whose = source_controller.unwrap_or(you);
            let stopped = ability && s.opponents_of(controller).contains(whose) && accepts(sources);
            (objects, stopped)
        } else if let Governed::CantBeTargetedBySpells { objects, spells } = rule.what {
            (objects, !ability && accepts(spells))
        } else if let Governed::CantBeTargetedByAbilities { objects, sources } = rule.what {
            (objects, ability && accepts(*sources))
        } else if let Governed::TargetedBySource(objects, sources) = rule.what {
            (objects, accepts(sources))
        } else if let Governed::CantBeTargetedByOnly(objects, what) = rule.what {
            // Of the printed words, whoever controls the spell or ability (see CR 115.1).
            (objects, only(what))
        } else {
            unreachable!("a rule about what can't be targeted");
        };
        if !stopped {
            continue;
        }
        objects = objects
            .filter(|slot| !matches_targeted_objects(s, t, slot, maker, controller, &words, spec));
        if objects.is_empty() {
            break;
        }
    }
    if !objects.is_empty() {
        // Lasting object-bound opponent-targeting bans (e.g. "Target creature can't be the target
        // of spells or abilities your opponents control this turn") keep the effect's controller,
        // not the creature's, so an opponent who controls the creature still can't target it.
        let of_kind = t.rules_of(RuleKind::CantBeTargeted);
        objects = objects.filter(|slot| {
            !super::restricted_by_an_effect(s, slot, of_kind)
                || !(s.object_rule_numbers(s.object_ref(slot), of_kind)).any(|by| {
                    s.players()
                        .in_seat_order()
                        .find(|player| player.index() == by as usize)
                        .is_some_and(|controller| s.opponents_of(controller).contains(you))
                })
        });
    }
    if t.group_rules_of(RuleKind::CantBeTargeted).is_empty() {
        objects
    } else {
        without_shielded(s, t, objects, you, by)
    }
}

/// Removes the battlefield permanents that the spell or ability `by`, which `you` control, can't
/// target because a resolved effect started a [`Governed::CantBeTargetedByOpponents`] rule about
/// them, or if it is a spell a [`Governed::CantBeTargetedByOpponentsSpells`] rule. Its filter is read now, for the player who
/// controlled the effect, so a permanent that player has gained since is one of them and one they
/// lost is not (see [CR 611.2c]): "A continuous effect generated by the resolution of a spell or
/// ability that doesn't modify the characteristics or change the controller of any objects modifies
/// the rules of the game, so it can affect objects that weren't affected when that continuous effect
/// began."
///
/// [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
#[cold]
#[inline(never)]
fn without_shielded<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    mut objects: Bitboard<L::Slot>,
    you: Seat,
    by: Targeting,
) -> Bitboard<L::Slot> {
    let of_kind = t.group_rules_of(RuleKind::CantBeTargeted);
    let opponents = s.opponents_of(you);
    for controller in s.players().in_seat_order() {
        for id in s.started_rules_for(controller).common(of_kind).iter() {
            let what = t.rule(id).what;
            let spell =
                |spells| !by.ability && accepts_source(t, spells, by.qualities, &Words::NONE);
            let (stopped, everyones) =
                if let Governed::CantBeTargetedByOpponentsSpells { spells, .. } = what {
                    (spell(spells), false)
                } else if let Governed::CantBeTargetedBySpells { spells, .. } = what {
                    (spell(spells), true)
                } else if let Governed::CantBeTargetedByOpponents(_) = what {
                    (true, false)
                } else {
                    unreachable!("a ban on targeting that an effect starts");
                };
            let shielded = (what.started_group()).expect("a ban on a set of permanents");
            if stopped && (everyones || opponents.contains(controller)) {
                objects = objects.filter(|slot| {
                    !(s.object(slot).on_battlefield()
                        && shielded.matches(s, t, slot, controller, &Words::NONE))
                });
            }
        }
    }
    objects
}

/// Whether `filter`, of a spell or of an ability's source, accepts these qualities of it.
fn accepts_source(t: &GameTable, filter: Filter, of: Qualities, words: &Words) -> bool {
    let has = |subtype| of.subtypes.contains(t.subtypes(), subtype);
    (filter.accepts_qualities((of.colors, of.types), &has, words))
        .expect("a filter of colors, card types and subtypes, as its check asks")
}

/// Whether `objects`, said by `maker`, which `controller` controls, names the object in `slot`.
fn matches_targeted_objects<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    maker: L::Slot,
    controller: Seat,
    words: &Words,
    objects: Objects,
) -> bool {
    if let Objects::All { zone, filter } = objects {
        s.object(slot).zone() == zone && filter.matches(s, t, slot, controller, words)
    } else if let Objects::And(one, other) = objects {
        [one, other]
            .into_iter()
            .any(|&objects| matches_targeted_objects(s, t, slot, maker, controller, words, objects))
    } else if objects == Objects::AttachedTo {
        s.object(maker).attached_to() == Some(slot)
    } else {
        objects == Objects::This && slot == maker
    }
}
