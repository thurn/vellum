// Generated from the card store by `just card header`: notes go below the end marker.
//! Tegwyll's Scouring {4}{B}{B}
//! Sorcery
//!
//! You may cast this spell as though it had flash by tapping three untapped creatures you control
//! with flying in addition to paying its other costs.
//! Destroy all creatures. Create three 1/1 black Faerie Rogue creature tokens with flying.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Tegwyll's Scouring
static FAERIE_ROGUE: CardDef = Token::FaerieRogueToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::TegwyllsScouring
    .casting(&[CastingOption::AdditionalForFlash {
        cost: ManaCost::NONE,
        parts: &[CostPart::tap_n(
            Filter::All(&[creature(), Filter::Keywords(Keywords::FLYING)]),
            3,
        )],
    }])
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy(permanents(Filter::Types(Types::CREATURE))),
        create_tokens(you(), &FAERIE_ROGUE, 3),
    ]))])
    .card()
    .creating(&[&FAERIE_ROGUE]);
