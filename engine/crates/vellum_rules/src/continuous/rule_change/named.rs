//! Rule changes that read the card name the permanent making them chose as it entered: "Activated
//! abilities of sources with the chosen name can't be activated unless they're mana abilities."
//! and "Spells with the chosen name can't be cast.", and those that keep the name chosen as the
//! effect that started them resolved: "Opponents can't cast spells with the chosen name until your
//! next turn." So do those that read the names of the cards exiled with the permanent making them:
//! "Your opponents can't cast spells with the same name as the exiled card.", and those that read the
//! names of permanents: "Players can't cast spells with the same name as a nontoken permanent." And
//! so do effects that
//! keep the names of the permanent they returned: "That creature's owner can't cast spells with the
//! same name as that creature until your next turn."
//!
//! Implements: none. Reads rule changes after continuous effects have applied.

use vellum_card::{
    ChosenKind, FaceIx, Filter, Governed, Named, Objects, RuleChange, SpecIx, Supertypes,
};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::filter::{Names, same_name};
use vellum_kernel::query::Copiable;

use super::super::change_rule_by;
use super::{maker_of, player_rules_of};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::filter::{self, Evaluate as _};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::{Duration, RuleId, RuleKind, Rules, State};
use crate::table::GameTable;

/// Of `objects`, those whose activated abilities `player` may activate as far as `rules`, rule
/// changes that stop activating the abilities of sources with a chosen name, say. Find the
/// permanents that named a card once for all candidate sources. A rule change is numbered once for the game, so each permanent that makes it
/// can choose a different name.
///
/// A source's names come from its copiable values (see [CR 707.2]). For a split card
/// (see [CR 709.4a]), the object "has the chosen name if one of its names is the chosen name."
/// A face-down permanent
/// "becomes a 2/2 face-down creature with no text, no name, no subtypes, and no mana cost"
/// (see [CR 708.2a]). The choice of a card outside this game has no name to match here.
/// "Each opponent" and "you" are read for the maker's controller (see [CR 109.5]): "For a
/// static ability, this is the current controller of the object it's on."
///
/// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
/// [CR 708.2a]: https://yawgatog.com/resources/magic-rules/#R7082a
/// [CR 709.4a]: https://yawgatog.com/resources/magic-rules/#R7094a
/// [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095
pub(super) fn unnamed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    rules: Rules,
    player: Seat,
    objects: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    if objects.is_empty() {
        return objects;
    }
    let mut allowed = objects;
    for name in prohibited_names(s, t, rules, player) {
        allowed = allowed.filter(|slot| !s.has_name(t, slot, name));
    }
    allowed
}

/// The card names that permanents making one of `rules` for `player` chose as they entered: a
/// rule change is numbered once for the game, so each permanent that makes it can choose a
/// different name. "Each opponent" and "you" are read for the maker's controller (see
/// [CR 109.5]): "For a static ability, this is the current controller of the object it's on."
/// The choice of a card outside this game has no name, and is not among them.
///
/// [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095
fn prohibited_names<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
    rules: Rules,
    player: Seat,
) -> impl Iterator<Item = &'static str> + 'a {
    s.chosen_names(t).filter_map(move |(maker, name)| {
        (made_for(s, t, rules, player, maker).next().is_some()).then_some(name)
    })
}

/// Of `rules`, those that the permanent in `maker` makes for `player` by an ability it has not
/// lost: "each opponent" and "you" are read for its controller.
pub(super) fn made_for<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
    rules: Rules,
    player: Seat,
    maker: L::Slot,
) -> impl Iterator<Item = RuleId> + 'a {
    let lost = s.any_abilities_lost();
    let made = player_rules_of(s, t, maker).common(rules);
    made.iter().filter(move |&id| {
        let p = &t.rule(id).players;
        (matches!(p, vellum_card::Players::EachPlayer)
            || filter::is_for(p, player, s.derived(maker).controller))
            && (!lost || maker_of(s, t, maker, id).is_some())
    })
}

/// Out of line: only a game with a card that stops casting by a chosen name comes here
/// (see [CR 601.3], see [CR 709.3a]).
///
/// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
/// [CR 709.3a]: https://yawgatog.com/resources/magic-rules/#R7093a
#[cold]
#[inline(never)]
pub(super) fn casts_a_prohibited_name<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    of_kind: Rules,
    player: Seat,
    (slot, spell): (L::Slot, Copiable<L>),
) -> bool {
    let in_force = s.rules_for(player).common(of_kind);
    if in_force.is_empty() {
        return false;
    }
    let by_exiled = (in_force.iter())
        .filter(|&id| matches!(t.rule(id).what, Governed::CastNamed(Named::ExiledWithThis)))
        .fold(Rules::NONE, Rules::with);
    let by_choice = in_force.without(by_exiled);
    let (of_permanents, by_choice) = of_permanents(t, by_choice);
    let names = Names::from(s.names_as_spell(t, slot, spell));
    prohibited_names(s, t, by_choice, player).any(|name| names.include(name))
        || started_names(s, t, by_choice, player).any(|name| names.include(name))
        || (!of_permanents.is_empty()
            && names_a_permanent(s, t, of_permanents, player, (names, spell, false)))
        || (!by_exiled.is_empty() && names_an_exiled_card(s, t, by_exiled, player, names))
}

/// Whether a rule change in force stops `player` from playing the card in `slot` as a land with its
/// face `face`, because that face has the name chosen as the effect began or a name chosen as the
/// permanent that says it entered ([`Governed::PlayLandsNamed`], see [CR 101.2]): "When a rule or
/// effect allows or directs something to happen, and another effect states that it can't happen,
/// the "can't" effect takes precedence." One test while no card of the game says it.
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
#[inline]
pub(crate) fn plays_a_prohibited_name<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
) -> bool {
    let of_kind = t.rules_of(RuleKind::CantPlayLandsNamed);
    !of_kind.is_empty() && has_a_prohibited_name(s, t, of_kind, player, (slot, face))
}

#[cold]
#[inline(never)]
fn has_a_prohibited_name<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    of_kind: Rules,
    player: Seat,
    (slot, face): (L::Slot, FaceIx),
) -> bool {
    let in_force = s.rules_for(player).common(of_kind);
    if in_force.is_empty() {
        return false;
    }
    let land = s.copiable(slot).turned(t, face);
    // "Lands with a name originally printed in the Arabian Nights expansion".
    let matching = |id: RuleId| {
        if let Governed::PlayMatchingLands(lands) = t.rule(id).what {
            Some(*lands)
        } else {
            None
        }
    };
    if (in_force.iter().filter_map(matching))
        .any(|lands| crate::casting::land::accepts_land(s, t, player, slot, face, lands))
    {
        return true;
    }
    let of_a_filter = (in_force.iter())
        .filter(|&id| matching(id).is_some())
        .fold(Rules::NONE, Rules::with);
    let (of_permanents, by_choice) = of_permanents(t, in_force.without(of_a_filter));
    let names = Names::from(s.names_as_spell(t, slot, land));
    prohibited_names(s, t, by_choice, player).any(|name| names.include(name))
        || started_names(s, t, by_choice, player).any(|name| names.include(name))
        || (!of_permanents.is_empty() && {
            // An effect may have made the card basic where it is, as in a library.
            let made_basic = s.supertypes(t, slot).contains(Supertypes::BASIC);
            names_a_permanent(s, t, of_permanents, player, (names, land, made_basic))
        })
}

/// The bans among `rules` on the names of permanents ([`Named::OfPermanent`],
/// [`Named::NonbasicOfPermanent`]), and the others.
fn of_permanents(t: &GameTable, rules: Rules) -> (Rules, Rules) {
    let of_permanents = (rules.iter())
        .filter(|&id| permanents_named(t, id).is_some())
        .fold(Rules::NONE, Rules::with);
    (of_permanents, rules.without(of_permanents))
}

/// The names of permanents that the rule change `id` bans, with the filter that finds them.
fn permanents_named(t: &GameTable, id: RuleId) -> Option<(Named, &'static Filter)> {
    let (Governed::CastNamed(named) | Governed::PlayLandsNamed(named)) = t.rule(id).what else {
        return None;
    };
    named.permanents().map(|permanents| (named, permanents))
}

/// Whether `card`, a spell with the face being cast or a card with the land face being played, has
/// a name in common with a permanent that one of `rules`, each a ban on the names of permanents,
/// names for `player` (see [CR 201.2a]): "An object with no name doesn't have the same name as any
/// other object". So a face-down spell or permanent matches nothing. The filter is read for the
/// controller of each permanent that makes the ban, and a basic land may be played where the ban is
/// on nonbasic ones ([`Named::NonbasicOfPermanent`]). With `made_basic`, an effect makes a card basic
/// whose face doesn't say so.
///
/// [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face of a card being played"
)]
fn names_a_permanent<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    rules: Rules,
    player: Seat,
    (names, card, made_basic): (Names, Copiable<L>, bool),
) -> bool {
    let basic = made_basic || card.face(t).supertypes.contains(Supertypes::BASIC);
    s.permanents_with_derived().any(|(maker, d)| {
        made_for(s, t, rules, player, maker)
            .filter_map(|id| permanents_named(t, id))
            .filter(|(named, _)| !(basic && matches!(named, Named::NonbasicOfPermanent(_))))
            .any(|(_, permanents)| {
                let words = s.words_of(maker);
                s.permanents_with_derived().any(|(slot, _)| {
                    same_name(names, s.names_of(t, slot))
                        && permanents.matches(s, t, slot, d.controller, &words)
                })
            })
    })
}

/// Whether `spell` has a name in common with a card exiled with a permanent that makes one of
/// `rules`, each a ban on such names, for `player` ([`Named::ExiledWithThis`]). Each permanent
/// bans the names of its own exiled cards (see [CR 607.2a]). A split card in exile has the names of
/// both halves (see [CR 709.4c]), and an adventurer card only that of its creature (see
/// [CR 716.4]), while `spell` has only those of the half or the Adventure being cast.
///
/// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
/// [CR 709.4c]: https://yawgatog.com/resources/magic-rules/#R7094c
/// [CR 716.4]: https://yawgatog.com/resources/magic-rules/#R7164
#[cold]
#[inline(never)]
fn names_an_exiled_card<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    rules: Rules,
    player: Seat,
    names: Names,
) -> bool {
    s.permanents_with_derived().any(|(maker, _)| {
        (made_for(s, t, rules, player, maker).next().is_some())
            && s.exiled_with(t, s.object_ref(maker))
                .any(|card| same_name(names, s.names_of(t, card)))
    })
}

/// The card names that `rules`, started for `player` by resolved effects, stop them from casting or
/// from playing as lands:
/// each effect keeps the name chosen as it resolved ([`Named::SpellChosen`]), so two of them stop
/// two names, and an effect about its target's names keeps one of them ([`Named::FirstTarget`]).
/// Each ends on its own (see [CR 611.2a]): "A continuous effect generated by the resolution of a
/// spell or ability lasts as long as stated by the spell or ability creating it".
///
/// [CR 611.2a]: https://yawgatog.com/resources/magic-rules/#R6112a
fn started_names<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
    rules: Rules,
    player: Seat,
) -> impl Iterator<Item = &'static str> + 'a {
    (s.started_rules_each(player, rules)).filter_map(|(id, by)| {
        if let Governed::CastNamed(Named::FirstTarget) = t.rule(id).what {
            return t.name_kept_as(by);
        }
        ChosenValue::<L>::of_x(ChosenKind::CardName, by)?
            .card_name(t)
            .filter(|name| !name.is_empty())
    })
}

/// Starts `rule` for `players`, a ban on casting spells with a name of the first target
/// ([`Named::FirstTarget`]): one effect for each name, so that each keeps one number. A split
/// permanent can have two (see [CR 201.2a]). A target the effect has moved is read as it last was
/// on the battlefield (see [CR 608.2h]): "if the effect has moved it from a public zone to a hidden
/// zone, the effect uses the object’s last known information." So a creature that was a copy, or had
/// its back face up, stops the name it had there and not the one its card has in the hand. One with
/// no name stops nothing (see [CR 201.2a]): "An object with no name doesn't have the same name as
/// any other object". A name that no card of the game has is no spell's, and starts nothing either.
///
/// [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
pub(in super::super) fn stop_the_targets_names<L: Layout>(
    run: &mut Run<'_, '_, L>,
    rule: &'static RuleChange,
    players: PlayerSet,
    duration: Duration,
) -> Result<Outcome<L>, Full> {
    let target = Objects::Target(SpecIx::new(0));
    let scene = run.scene();
    let moved = scene.moved(target).next().map(|known| known.names(scene.t));
    let names = moved.or_else(|| {
        let slot = scene.objects(target).sole()?;
        Some(scene.s.names_of(scene.t, slot))
    });
    let mut did = Outcome::NOTHING;
    let names = names.unwrap_or_default();
    // Of the names of all cards of a kind, those that some card of the game has.
    let table = scene.t;
    let others = (table.names().iter())
        .filter(|_| names.has_all_of_a_kind())
        .filter_map(|&number| table.name_kept_as(u32::try_from(number).ok()?.checked_add(1)?))
        .filter(|&name| names.include(name) && !names.own().any(|own| own == name));
    let names: Vec<_> = names.own().chain(others).collect();
    for name in names {
        let (game, resolution) = run.resolving();
        if let Some(kept) = game.table.number_to_keep(name) {
            change_rule_by(game, resolution, rule, Some(kept), players, duration)?;
            did = Outcome::of(Bitboard::EMPTY, 1)?;
        }
    }
    Ok(did)
}
