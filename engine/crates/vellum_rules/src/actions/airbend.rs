//! Airbend ([CR 701.65]).
//!
//! [CR 701.65]: https://yawgatog.com/resources/magic-rules/#R70165
//!
//! Implements: CR 701.65

use vellum_card::{Act, CastTerms, Objects};

use crate::casting::start;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::event::{EventKind, Reason};
use crate::state::{Duration, Zone};
use crate::{stack, zones};

/// [`Effect::Airbend`](vellum_card::Effect::Airbend) ([CR 701.65a]): "Certain spells and
/// abilities instruct a player to airbend one or more permanents and/or spells. To do so, that
/// player exiles those objects. For each card exiled this way, for as long as it remains
/// exiled, its owner may cast it by paying {2} rather than paying its mana cost."
///
/// The objects leave together. A spell leaves the stack without resolving and without being
/// countered, so one that can't be countered is exiled too. Each card of a merged permanent
/// gets a permission of its own, and a token or a copy of a spell gets none, since it is no
/// card. The permission ends as the card leaves exile, as every casting permission does (see
/// CR 400.7). A land card has one that nothing can use: it lets its owner cast the card, and a
/// land can't be cast. The outcome is the objects in exile.
///
/// The player airbent once, however many objects there were, if any was exiled ([CR 701.65b]):
/// "An ability that triggers whenever a player airbends triggers when that player exiles one or
/// more objects as a result of an instruction to airbend."
///
/// [CR 701.65a]: https://yawgatog.com/resources/magic-rules/#R70165a
/// [CR 701.65b]: https://yawgatog.com/resources/magic-rules/#R70165b
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Full> {
    let objects = run.scene().objects(objects).filter(|slot| {
        matches!(
            run.state().object(slot).zone(),
            Zone::Battlefield | Zone::Stack
        )
    });
    let objects = run.without_protected_tokens(objects);
    if objects.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    run.remember(objects)?;
    let found = run.with_piles(objects);
    let taker = run.taker();
    let before = run.tokens_in(found);
    let game = run.game();
    // No spell is exiled by a replacement here, since each already goes to exile.
    let objects = stack::unstack(game, objects, Zone::Exile)?;
    zones::move_all_by(game, taker, objects, Zone::Exile, Reason::Airbent)?;
    let airbent = run.now_exiled(found)?;
    let airbent = run.moved_from(airbent, found, before);
    let (duration, terms) = (Duration::Indefinite, CastTerms::AIRBENT);
    start::permit_cards(run, None, airbent.objects, duration, terms, false)?;
    let game = run.game();
    if airbent.did && game.table.listens_anywhere().hears(EventKind::Acted) {
        stack::trigger::player_acted(game.state, game.table, taker, Act::Airbends)?;
    }
    Ok(airbent)
}
