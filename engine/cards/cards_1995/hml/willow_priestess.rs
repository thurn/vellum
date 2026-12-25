// Generated from the card store by `just card header`: notes go below the end marker.
//! Willow Priestess {2}{G}{G}
//! Creature — Faerie Druid, 2/2
//!
//! {T}: You may put a Faerie permanent card from your hand onto the battlefield.
//! {2}{G}: Target green creature gains protection from black until end of turn.
// End of the generated card header.
// Provisional (unread 216449d3fed5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WillowPriestess
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(
                    Zone::Hand,
                    &you(),
                    Filter::All(&[
                        Filter::Types(Types::PERMANENT),
                        Filter::Subtype(Subtype::Faerie),
                    ]),
                ),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield(those())),
        ])),
        Ability::activated(Cost::mana(mana("{2}{G}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Colors(Colors::GREEN),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddProtection(Protection::Colors(
                    Colors::BLACK,
                ))],
                Duration::EndOfTurn,
            )),
    ])
    .card();
