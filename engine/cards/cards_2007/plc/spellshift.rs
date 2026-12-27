// Generated from the card store by `just card header`: notes go below the end marker.
//! Spellshift {3}{U}
//! Instant
//!
//! Counter target instant or sorcery spell. Its controller reveals cards from the top of their
//! library until they reveal an instant or sorcery card. That player may cast that card without
//! paying its mana cost. Then the player shuffles.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Spellshift
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Spell, instant_or_sorcery()))
        .effect(&sequence(&[
            counter(target()),
            reveal_until(its_controller(), instant_or_sorcery()),
            may_cast_free(its_controller(), Objects::LastOfThose),
            shuffle(its_controller()),
        ]))])
    .card();
