// Generated from the card store by `just card header`: notes go below the end marker.
//! Jhoira, Ageless Innovator {U}{R}
//! Legendary Creature — Human Artificer, 2/3
//!
//! {T}: Put two ingenuity counters on Jhoira, then you may put an artifact card with mana value X
//! or less from your hand onto the battlefield, where X is the number of ingenuity counters on
//! Jhoira.
// End of the generated card header.
// Provisional (unread 05bcbe0d911c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JhoiraAgelessInnovator
    .abilities(
        &[Ability::activated(Cost::TAP).where_x().effect(&sequence(&[
            add_counters(this(), CounterKind::Ingenuity, 2),
            sequence(&[
                may_choose_hidden(
                    you(),
                    cards_in(
                        Zone::Hand,
                        &you(),
                        Filter::All(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::stat(
                                Stat::ManaValue,
                                Comparison::AtMost,
                                StatValue::Amount(&Amount::Counters(
                                    Objects::This,
                                    CounterKind::Ingenuity,
                                )),
                            ),
                        ]),
                    ),
                    Prompt::new(Purpose::Look)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&onto_battlefield(those())),
            ]),
        ]))],
    )
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
