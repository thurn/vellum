// Generated from the card store by `just card header`: notes go below the end marker.
//! Starfall Invocation {3}{W}{W}
//! Sorcery
//!
//! Gift a card (You may promise an opponent a gift as you cast this spell. If you do, they draw a
//! card before its other effects.)
//! Destroy all creatures. If the gift was promised, return a creature card put into your graveyard
//! this way to the battlefield under your control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::GIFT_A_CARD;

pub static CARD: CardDef = Printed::StarfallInvocation
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::gift_promised(&GIFT_A_CARD),
        destroy(permanents(creature())),
        if_then(
            Condition::Paid(CastingKind::Gift),
            &sequence(&[
                choose(
                    you(),
                    matching(
                        &Objects::DestroyedBySpell,
                        Filter::All(&[creature(), Filter::Owned(&Players::You)]),
                    ),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&onto_battlefield_under(those(), you())),
            ]),
        ),
    ]))])
    .casting(&[CastingOption::Gift])
    .card();
