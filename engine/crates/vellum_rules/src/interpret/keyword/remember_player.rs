//! A permanent that an instruction put onto the battlefield remembers a player
//! ([`KeywordEffect::RememberPlayer`]), as one remembers a player chosen as it entered.
//!
//! Implements: none. The linked abilities that read it are the parent module's (see CR 607.2).
//!
//! [`KeywordEffect::RememberPlayer`]: vellum_card::KeywordEffect::RememberPlayer

use vellum_card::{Objects, Players};
use vellum_kernel::chosen::ChosenValue;

use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::Zone;

/// Each of `objects` that is on the battlefield remembers `player`. With no one player, or
/// nothing that arrived, nothing is remembered.
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    player: Players,
) -> Result<Outcome<L>, Full> {
    let slots = run.scene().objects(objects);
    let slots = slots & run.state().in_zone(Zone::Battlefield);
    let Some(player) = run.one(player) else {
        return Ok(Outcome::NOTHING);
    };
    for slot in slots {
        run.game()
            .state
            .link_chosen(slot, ChosenValue::Player(player))?;
    }
    Ok(Outcome::acted_on(run.state(), slots))
}
