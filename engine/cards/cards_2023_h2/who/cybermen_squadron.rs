// Generated from the card store by `just card header`: notes go below the end marker.
//! Cybermen Squadron {7}
//! Artifact Creature — Cyberman, 5/5
//!
//! Nonlegendary artifact creatures you control have myriad. (Whenever a creature with myriad
//! attacks, for each opponent other than defending player, you may create a token copy that's
//! tapped and attacking that player or a planeswalker they control. Exile the tokens at end of
//! combat.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONLEGENDARY_ARTIFACT_CREATURES_YOU_CONTROL: Objects = permanents(Filter::All(&[
    Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
    Filter::Types(Types::ARTIFACT),
    creature(),
    yours(),
]));

pub static CARD: CardDef = Printed::CybermenSquadron
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: NONLEGENDARY_ARTIFACT_CREATURES_YOU_CONTROL,
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::myriad()])
    .card();
