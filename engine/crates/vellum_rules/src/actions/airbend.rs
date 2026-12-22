//! Airbend ([CR 701.65]).
//!
//! [CR 701.65]: https://yawgatog.com/resources/magic-rules/#R70165
//!
//! Implements: CR 701.65

use vellum_card::{CastTerms, Objects};

use crate::casting::start;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::event::Reason;
use crate::state::{Duration, Zone};
use crate::zones;

/// [`Effect::Airbend`](vellum_card::Effect::Airbend) of permanents ([CR 701.65a]): "Certain
/// spells and abilities instruct a player to airbend one or more permanents and/or spells. To do
/// so, that player exiles those objects. For each card exiled this way, for as long as it remains
/// exiled, its owner may cast it by paying {2} rather than paying its mana cost."
///
/// The permanents leave together. Each card of a merged permanent gets a permission of its own,
/// and a token gets none, since it is no card. The permission ends as the card leaves exile, as
/// every casting permission does (see CR 400.7). A land card has one that nothing can use: it
/// lets its owner cast the card, and a land can't be cast. The outcome is the cards in exile.
///
/// [CR 701.65a]: https://yawgatog.com/resources/magic-rules/#R70165a
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Full> {
    let permanents = run.permanents(objects).slots();
    if permanents.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    run.remember(permanents)?;
    let found = run.with_piles(permanents);
    let taker = run.taker();
    zones::move_all_by(run.game(), taker, permanents, Zone::Exile, Reason::Airbent)?;
    let airbent = run.now_in(found, Zone::Exile);
    let (duration, terms) = (Duration::Indefinite, CastTerms::AIRBENT);
    start::permit_cards(run, None, airbent.objects, duration, terms)?;
    Ok(airbent)
}
