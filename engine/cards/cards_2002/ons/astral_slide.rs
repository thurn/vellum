// Generated from the card store by `just card header`: notes go below the end marker.
//! Astral Slide {2}{W}
//! Enchantment
//!
//! Whenever a player cycles a card, you may exile target creature. If you do, return that card to
//! the battlefield under its owner's control at the beginning of the next end step.
// End of the generated card header.
// Provisional (unread 7f182f77deaa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AstralSlide
    .abilities(&[
        Ability::triggered(
            &const { Trigger::cycles(Players::EachPlayer, vellum_card::Subject::A(Filter::Any)) },
        )
        .target(&TargetSpec::creature())
        .effect(&may(
            you(),
            &sequence(&[
                exile(target()),
                if_then(Condition::Did, &delay_with(1, those())),
            ]),
        )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .card();
