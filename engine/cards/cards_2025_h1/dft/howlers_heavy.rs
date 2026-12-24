// Generated from the card store by `just card header`: notes go below the end marker.
//! Howler's Heavy {3}{U}
//! Creature — Seal Pirate, 3/4
//!
//! Cycling {1}{U} ({1}{U}, Discard this card: Draw a card.)
//! When you cycle this card, target creature or Vehicle an opponent controls gets -3/-0 until end
//! of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HowlersHeavy
    .abilities(&[
        Ability::cycling(mana("{1}{U}")),
        Ability::triggered(&Trigger::CYCLED)
            .in_zones(ZoneSet::GRAVEYARD.union(ZoneSet::EXILE))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                    Filter::All(&[
                        Filter::Subtype(Subtype::Vehicle),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-3, 0)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
