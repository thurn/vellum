// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindwrack Liege {3}{U/R}{U/R}{U/R}
//! Creature — Horror, 4/4
//!
//! Other blue creatures you control get +1/+1.
//! Other red creatures you control get +1/+1.
//! {U/R}{U/R}{U/R}{U/R}: You may put a blue or red creature card from your hand onto the
//! battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindwrackLiege
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                creature(),
                yours(),
                Filter::Colors(Colors::BLUE),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                creature(),
                yours(),
                Filter::Colors(Colors::RED),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::mana(mana("{U/R}{U/R}{U/R}{U/R}"))).effect(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(
                    Zone::Hand,
                    &Players::You,
                    Filter::All(&[
                        creature(),
                        Filter::AnyOf(&[Filter::Colors(Colors::BLUE), Filter::Colors(Colors::RED)]),
                    ]),
                ),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield(those())),
        ])),
    ])
    .card();
