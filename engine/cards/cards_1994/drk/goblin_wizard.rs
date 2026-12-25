// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Wizard {2}{R}{R}
//! Creature — Goblin Wizard, 1/1
//!
//! {T}: You may put a Goblin permanent card from your hand onto the battlefield.
//! {R}: Target Goblin gains protection from white until end of turn.
// End of the generated card header.
// Provisional (unread d36454d4fb95, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinWizard
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(
                    Zone::Hand,
                    &you(),
                    Filter::All(&[
                        Filter::Types(Types::PERMANENT),
                        Filter::Subtype(Subtype::Goblin),
                    ]),
                ),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield(those())),
        ])),
        Ability::activated(Cost::mana(mana("{R}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Goblin),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddProtection(Protection::Colors(
                    Colors::WHITE,
                ))],
                Duration::EndOfTurn,
            )),
    ])
    .card();
