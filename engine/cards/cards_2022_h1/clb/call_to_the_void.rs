// Generated from the card store by `just card header`: notes go below the end marker.
//! Call to the Void {4}{B}
//! Sorcery
//!
//! Each player secretly chooses a creature they control and a creature they don't control. Then
//! those choices are revealed. Destroy each creature chosen this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CallToTheVoid
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::secret_creature_pair(),
        destroy(those()),
    ]))])
    .card();
