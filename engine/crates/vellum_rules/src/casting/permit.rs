//! Starting a permission to cast a card, for an effect that says so, and making a card in
//! exile plotted.
//!
//! Implements: CR 702.170c

use std::num::NonZeroU16;

use vellum_card::{CastTerms, Face, FaceIx, PermitStatus};

use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::{Event, EventKind};
use crate::resolution::Resolution;
use crate::stack::trigger;
use crate::state::{
    CastLimit, Continuous, Duration, FacesPermitted, Free, Instead, ObjectRef, Permission, Plays,
    SpendAs, State, Zone,
};
use crate::table::{Capability, GameTable};

/// What a permission has beyond its [`CastTerms`].
#[derive(Clone, Copy, Default)]
pub(super) struct Beyond {
    /// The player may cast some spells under it without paying their mana costs
    /// ([`Permission::free`]).
    pub(super) free_matching: bool,
    /// The limit it shares with the permissions given with it ([`Permission::limit`]).
    pub(super) limit: Option<CastLimit>,
}

/// Lets the player cast this incarnation of the card under the effect's terms
/// (see [CR 601.3]): "A player can begin to cast a spell only if a rule or effect allows
/// that player to cast it". Warp uses a window that opens on a later turn (see [CR 702.185a]):
/// "Its owner may cast this card after the current turn has ended for as long as it
/// remains exiled."
///
/// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
/// [CR 702.185a]: https://yawgatog.com/resources/magic-rules/#R702185a
pub(super) fn grant<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &Resolution<'_, L>,
    object: ObjectRef<L>,
    player: Seat,
    duration: Duration,
    terms: CastTerms,
    beyond: Beyond,
) -> Result<(), Full> {
    let plotted = terms.status == PermitStatus::Plotted;
    let color = terms.of_one_color();
    let mut terms = permission_on(game, object, player, terms);
    if let Some(color) = color {
        let words = game.state.entry_words(&resolution.entry);
        terms.faces = FacesPermitted::of_color(color.read(&words));
    }
    if beyond.free_matching {
        terms.free = Free::Some;
    }
    terms.plays = terms.plays.limited(beyond.limit);
    if plotted && !in_exile(game, object) {
        return Ok(());
    }
    permit(game, resolution, object, terms, duration)?;
    if plotted {
        became_plotted(game, object)?;
    }
    Ok(())
}

/// The permission for `player` to cast `object` that the effect's `terms` say.
fn permission_on<L: Layout>(
    game: &Game<'_, L>,
    object: ObjectRef<L>,
    player: Seat,
    terms: CastTerms,
) -> Permission {
    Permission {
        player,
        increase: terms.costs_more,
        faces: FacesPermitted::of(&terms),
        replacement: super::terms::replacement(&terms),
        unavailable_on_turn: (terms.later_turns)
            .then(|| NonZeroU16::new(game.state.turn().number()))
            .flatten(),
        free: if terms.pay_life_mana_value {
            Free::ForLife
        } else {
            Free::every(terms.free)
        },
        // The definition check holds `instead` to generic mana.
        instead: if terms.waterbends_mana_value {
            Some(Instead::waterbend(waterbent_mana_value(game, object)))
        } else {
            terms.instead.map(|cost| Instead::pay(cost.generic))
        },
        during_your_turn: terms.during_your_turn,
        plays: if terms.permanents_tapped {
            Plays::PermanentsTapped(None)
        } else if terms.played {
            Plays::Lands {
                tapped: terms.lands_tapped,
                limit: None,
            }
        } else {
            Plays::Spells(None)
        },
        spends: SpendAs::of(terms),
        status: if terms.only_if.is_some() {
            PermitStatus::Conditional
        } else if terms.affinity.is_some() {
            PermitStatus::WithAffinity
        } else {
            terms.status
        },
    }
}

/// The exiled card `object` becomes plotted: `player` may cast it on a later turn as a plotted
/// card ([`CastTerms::PLOTTED`]), and "when this card becomes plotted" triggers. `source` is the
/// card whose ability or spell did it ([CR 702.170c]): "In addition to the plot special action,
/// some spells and abilities cause a card in exile to become plotted." Nothing happens for a
/// card that is no longer in exile.
///
/// [CR 702.170c]: https://yawgatog.com/resources/magic-rules/#R702170c
#[cold]
#[inline(never)]
pub(crate) fn plot<L: Layout>(
    game: &mut Game<'_, L>,
    source: L::Card,
    object: ObjectRef<L>,
    player: Seat,
) -> Result<(), Full> {
    if !in_exile(game, object) {
        return Ok(());
    }
    let terms = permission_on(game, object, player, CastTerms::PLOTTED);
    let permission = Continuous::Cast(object, terms);
    (game.state).start_effect(source, permission, Duration::Indefinite)?;
    became_plotted(game, object)
}

/// Whether `object` is still the card it was, in exile, where alone a card can be plotted.
fn in_exile<L: Layout>(game: &Game<'_, L>, object: ObjectRef<L>) -> bool {
    game.state.is_current(object) && game.state.object(object.slot).zone() == Zone::Exile
}

/// Raises [`Event::BecomesPlotted`], only in a game with a card that listens for it.
fn became_plotted<L: Layout>(game: &mut Game<'_, L>, card: ObjectRef<L>) -> Result<(), Full> {
    if game
        .table
        .listens_anywhere()
        .hears(EventKind::BecomesPlotted)
    {
        let event = Event::BecomesPlotted { card };
        trigger::match_event(game.state, game.table, &event)?;
    }
    Ok(())
}

/// Starts a permission from `source` for `player` to cast or play `object` under `terms` for
/// `duration`, if `object` is still that incarnation (see [CR 400.7], [CR 601.3]).
///
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
/// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
#[cold]
#[inline(never)]
pub(crate) fn grant_from_source<L: Layout>(
    game: &mut Game<'_, L>,
    source: L::Card,
    object: ObjectRef<L>,
    player: Seat,
    duration: Duration,
    terms: CastTerms,
) -> Result<(), Full> {
    if !game.state.is_current(object) {
        return Ok(());
    }
    let permission = permission_on(game, object, player, terms);
    (game.state).start_effect(source, Continuous::Cast(object, permission), duration)
}

/// Starts a permission of what is resolving to cast the card `object`, if it is still that
/// object.
pub(crate) fn permit<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &Resolution<'_, L>,
    object: ObjectRef<L>,
    terms: Permission,
    duration: Duration,
) -> Result<(), Full> {
    if !game.state.is_current(object) {
        return Ok(());
    }
    if duration.bound_to_source() {
        // See CR 611.2b: the permission starts only if the duration does.
        return crate::continuous::start(
            game,
            resolution,
            Continuous::Cast(object, terms),
            duration,
        );
    }
    let source = resolution.entry.card();
    (game.state).start_effect(source, Continuous::Cast(object, terms), duration)
}

/// The mana value of the exiled card `object`, for a permission to cast it "by waterbending {X}
/// rather than paying its mana cost, where X is its mana value". A card's mana value away from
/// the stack doesn't change, so the permission keeps it as it starts. More than a byte holds
/// stops at 255.
#[cold]
#[inline(never)]
fn waterbent_mana_value<L: Layout>(game: &Game<'_, L>, object: ObjectRef<L>) -> u8 {
    if !game.state.is_current(object) {
        return 0;
    }
    let value = game.state.mana_value(game.table, object.slot);
    u8::try_from(value).unwrap_or(u8::MAX)
}

/// Whether `terms` let their player cast the card in `slot` as its face `face`.
#[inline]
pub(super) fn allows_face<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    terms: &Permission,
    slot: L::Slot,
    face: FaceIx,
) -> bool {
    match terms.faces {
        FacesPermitted::InstantsAndSorceries
        | FacesPermitted::AdventureOnly
        | FacesPermitted::Creatures
        | FacesPermitted::Noncreatures
        | FacesPermitted::Artifacts
        | FacesPermitted::Permanents
        | FacesPermitted::ThreeColors
        | FacesPermitted::OfColor(_) => allows_that_face(s, t, terms, slot, face),
        FacesPermitted::Any | FacesPermitted::NotAdventure | FacesPermitted::Lands => {
            terms.allows_face(face, &Face::EMPTY)
        }
    }
}

/// [`allows_face`] of a permission for some kinds of spell alone, or for an Adventure, which reads
/// the face the spell would have (see CR 716.3a on an Adventure and see CR 712.8a on a double-faced
/// card). Out of line: only a game with such a permission comes here.
#[cold]
#[inline(never)]
#[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
fn allows_that_face<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    terms: &Permission,
    slot: L::Slot,
    face: FaceIx,
) -> bool {
    let printed = s.copiable(slot).turned(t, face).face(t);
    let by_reach = matches!(
        terms.faces,
        FacesPermitted::OfColor(_) | FacesPermitted::ThreeColors | FacesPermitted::Artifacts
    );
    if by_reach && t.can(Capability::ReachesElsewhere) {
        // An effect such as "spells are red in addition to their other colors" gives the spell
        // colors that its face does not print, and "nonland permanent spells you control are
        // artifacts in addition to their other types" gives it a card type.
        let spell = s.spell_characteristics(t, slot, face);
        let (colors, types) = (spell.colors, spell.types);
        let face_now = Face {
            colors,
            types,
            ..*printed
        };
        return terms.allows_face(face, &face_now);
    }
    terms.allows_face(face, printed)
}
