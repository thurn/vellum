// Generated from the card store by `just card header`: notes go below the end marker.
//! Connive {2}{U/B}{U/B}
//! Sorcery
//!
//! Gain control of target creature with power 2 or less.
//!
//! Concoct {3}{U}{B}
//! Sorcery
//!
//! Surveil 3, then return a creature card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::ConniveConcoct,
    PrintedShape::Connive,
    &[
        Printed::Connive.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(2)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::Indefinite,
            ))]),
        Printed::Concoct
            .abilities(&[Ability::spell().effect(&sequence(&[
                surveil(you(), 3),
                sequence(&[
                    choose(
                        you(),
                        cards_in(Zone::Graveyard, &you(), Filter::Types(Types::CREATURE)),
                        Prompt::new(Purpose::Choose)
                            .most(1)
                            .places(Place::Battlefield, Place::None),
                    ),
                    put_onto_battlefield(const { &onto_battlefield(those()) }),
                ]),
            ]))])
            .wordings(&[Wording::of(0).joined(&[Join::Then])]),
    ],
);

