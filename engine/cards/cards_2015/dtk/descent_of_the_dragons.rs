// Generated from the card store by `just card header`: notes go below the end marker.
//! Descent of the Dragons {4}{R}{R}
//! Sorcery
//!
//! Destroy any number of target creatures. For each creature destroyed this way, its controller
//! creates a 4/4 red Dragon creature token with flying.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Descent of the Dragons
static DRAGON: CardDef = Token::DragonTokenR44.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::DescentOfTheDragons
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            u8::MAX,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            destroy(target()),
            create_tokens_arriving(
                each_player(),
                &DRAGON,
                Amount::ThoseOf(that_player()),
                Arrival::NONE,
            ),
        ]))])
    .card()
    .creating(&[&DRAGON]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
