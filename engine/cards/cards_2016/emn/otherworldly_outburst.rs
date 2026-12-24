// Generated from the card store by `just card header`: notes go below the end marker.
//! Otherworldly Outburst {R}
//! Instant
//!
//! Target creature gets +1/+0 until end of turn. When that creature dies this turn, create a 3/2
//! colorless Eldrazi Horror creature token.
// End of the generated card header.
// Provisional (unread 5813bfe320cb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Otherworldly Outburst
static ELDRAZI_HORROR: CardDef = Token::EldraziHorrorToken.card();

pub static CARD: CardDef = Printed::OtherworldlyOutburst
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(1, 0)],
                    Duration::EndOfTurn,
                ),
                delay_with(1, target()),
            ])),
        Ability::triggered(
            &Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::Carried(Filter::Types(Types::CREATURE)),
            )
            .until(Duration::EndOfTurn),
        )
        .effect(&create_tokens(you(), &ELDRAZI_HORROR, 1)),
    ])
    .card()
    .creating(&[&ELDRAZI_HORROR]);
