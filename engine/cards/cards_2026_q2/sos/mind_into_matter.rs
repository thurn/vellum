// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind into Matter {X}{G}{U}
//! Sorcery
//!
//! Draw X cards. Then you may put a permanent card with mana value X or less from your hand onto
//! the battlefield tapped.
// End of the generated card header.
// Provisional (unread 9f97092d4634, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::MindIntoMatter
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::StopThen])
        .effect(&sequence(&[
            Effect::Draw {
                player: you(),
                count: Amount::X,
            },
            sequence(&[
                may_choose_hidden(
                    you(),
                    cards_in(
                        Zone::Hand,
                        &you(),
                        Filter::All(&[Filter::Types(Types::PERMANENT), mana_value_at_most_x()]),
                    ),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&PutOnto {
                    tapped: true,
                    ..onto_battlefield(those())
                }),
            ]),
        ]))])
    .card();
