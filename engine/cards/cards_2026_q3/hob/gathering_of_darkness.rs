// Generated from the card store by `just card header`: notes go below the end marker.
//! Gathering of Darkness {3}{B}
//! Sorcery
//!
//! Return up to one target creature card from your graveyard to your hand.
//! Amass Goblins 3. (Put three +1/+1 counters on an Army you control. It's also a Goblin. If you
//! don't control an Army, create a 0/0 black Goblin Army creature token first.)
// End of the generated card header.
// Provisional (unread 6c4535aea7e8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GatheringOfDarkness
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            amass(crate::tokens::GOBLINS, 3),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card()
    .creating(&[&crate::tokens::GOBLIN_ARMY]);
