//! Regeneration shields that do something more as they are used
//! ([`vellum_card::Effect::RegenerateThen`]): "When it regenerates this way, put a +1/+1 counter on
//! it", which triggers, and "You gain control of that creature if it regenerates this way", which is
//! part of the replacement.
//!
//! With such a shield beside another effect that would replace the destruction, the permanent's
//! controller chooses which applies ([`super::umbra_armor`], see CR 616.1), and the shield is named by
//! the object whose spell or ability made it, or by the player it keeps where that object made shields
//! for different players. A shield that is not used does nothing.
//!
//! Implements: none. Finds these shields and carries out what follows (see CR 701.19a).

use vellum_kernel::Number as _;
use vellum_kernel::effects::RegenerationRider;
use vellum_kernel::reference::Permanent;

use super::destruction::can_be_regenerated;
use super::umbra_armor::Cause;
use crate::decision::Opt;
use crate::fixed::Full;
use crate::game::Game;
use crate::layout::Layout;
use crate::stack::trigger;
use crate::state::{ObjectRef, PendingTrigger, State, TriggerInfo, Zone};
use crate::table::GameTable;

/// The object that stands for a shield on `permanent` which does `then`, in the choice among several:
/// the one whose spell or ability made it, or the card it has become in a public zone, as a resolved
/// instant is in its owner's graveyard. Once no player can see it there, as a copy of a spell that has
/// ceased to exist, the permanent itself stands for the shield, so that it is never taken for one that
/// only regenerates ([`Opt::Done`]).
fn shown<L: Layout>(s: &State<L>, permanent: Permanent<L>, then: &RegenerationRider<L>) -> L::Slot {
    let seen = |source: &ObjectRef<L>| {
        let o = s.object(source.slot);
        s.is_current(*source) || !o.is_token() && matches!(o.zone(), Zone::Graveyard | Zone::Exile)
    };
    then.of
        .source
        .filter(seen)
        .map_or(permanent.slot(), |source| source.slot)
}

/// The option that stands for a shield on `permanent` which does `then`: the object that [`shown`]
/// finds. Shields of that object which keep different players are not alike, as when an
/// ability that regenerates its source and names an opponent was activated for two of them, so each of those is the player it keeps.
pub(super) fn option<L: Layout>(
    s: &State<L>,
    permanent: Permanent<L>,
    then: &RegenerationRider<L>,
) -> Opt<L> {
    let by = shown(s, permanent, then);
    let unlike = |other: RegenerationRider<L>| {
        other.player != then.player && shown(s, permanent, &other) == by
    };
    match then.player {
        Some(player) if s.regeneration_shields(permanent).flatten().any(unlike) => {
            Opt::Player(player)
        }
        _ => Opt::Object(by),
    }
}

/// What the earliest shield on `permanent` that `chosen` stands for does as it is used, where the
/// destruction may be replaced by regeneration (see CR 701.19c).
pub(super) fn named<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    permanent: Permanent<L>,
    cause: Cause,
    chosen: Opt<L>,
) -> Option<RegenerationRider<L>> {
    if !can_be_regenerated(s, t, permanent, cause.regeneration) {
        return None;
    }
    (s.regeneration_shields(permanent).flatten()).find(|then| option(s, permanent, then) == chosen)
}

/// Has what a used shield says follow, for the permanent it regenerated: a reflexive ability
/// triggers (see [CR 603.12]), and any other effect happens now. Either names the player the shield
/// keeps as [`vellum_card::Players::ThatPlayer`]. Nothing follows for a player who has
/// left the game.
///
/// [CR 603.12]: https://yawgatog.com/resources/magic-rules/#R60312
pub(super) fn follow<L: Layout>(
    game: &mut Game<'_, L>,
    regenerated: ObjectRef<L>,
    then: RegenerationRider<L>,
) -> Result<(), Full> {
    let RegenerationRider { of, player } = then;
    let you = of.controller.seat();
    if !game.state.players().contains(you) {
        return Ok(());
    }
    let info = TriggerInfo::new(Some(regenerated), player.unwrap_or(you), L::Count::ZERO);
    let ability = trigger::ability(game.table, &of);
    crate::coverage::hit(ability);
    if ability.trigger().is_none() {
        return super::exiled_by::carry_out(game, of, info);
    }
    let pending = PendingTrigger {
        of,
        info,
        words: None,
        batch: Default::default(),
    };
    trigger::enqueue_reflexive(game.state, game.table, pending)
}
