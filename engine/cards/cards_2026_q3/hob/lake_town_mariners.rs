// Generated from the card store by `just card header`: notes go below the end marker.
//! Lake-town Mariners {4}{U}{U}
//! Creature — Human Citizen, 6/5
//!
//! Vigilance
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//!
//! Gone Fishing {3}{U}
//! Instant — Adventure
//!
//! Exile two target creatures and/or lands you control, then return them to the battlefield under
//! their owner's control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::LakeTownMariners,
    PrintedShape::LakeTownMariners,
    &[
        Printed::LakeTownMariners
            .keywords(Keywords::VIGILANCE)
            .abilities(&[Ability::ward(Cost::mana(mana("{2}")))]),
        Printed::GoneFishing
            .abilities(&[Ability::spell()
                .target(&TargetSpec::exactly(
                    2,
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]),
                        Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
                    ]),
                ))
                .effect(&sequence(&[
                    exile(target()),
                    put_onto_battlefield(&onto_battlefield(those())),
                ]))])
            .wordings(&[Wording::of(0).joined(&[Join::Then])]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
