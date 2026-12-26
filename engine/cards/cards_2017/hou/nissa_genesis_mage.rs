// Generated from the card store by `just card header`: notes go below the end marker.
//! Nissa, Genesis Mage {5}{G}{G}
//! Legendary Planeswalker — Nissa, loyalty 5
//!
//! +2: Untap up to two target creatures and up to two target lands.
//! −3: Target creature gets +5/+5 until end of turn.
//! −10: Look at the top ten cards of your library. You may put any number of creature and/or land
//! cards from among them onto the battlefield. Put the rest on the bottom of your library in a
//! random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NissaGenesisMage
    .abilities(&[
        Ability::activated(Cost::loyalty(2))
            .targeting(&[
                TargetSpec::up_to(2, TargetKind::Permanent, Filter::Types(Types::CREATURE)),
                TargetSpec::up_to(2, TargetKind::Permanent, Filter::Types(Types::LAND)),
            ])
            .effect(&sequence(&[
                Effect::Untap(target()),
                Effect::Untap(nth_target(1)),
            ])),
        Ability::activated(Cost::loyalty(-3))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(5, 5)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::loyalty(-10)).effect(&dig_choose(
            you(),
            10,
            &Choose {
                count: u8::MAX,
                up_to: true,
                filter: Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::LAND),
                ]),
                to: PutTo::Battlefield { tapped: false },
                different: None,
            },
            LibraryRest::Bottom(LibraryOrder::Random),
        )),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
