// Generated from the card store by `just card header`: notes go below the end marker.
//! Psionic Ritual {4}{U}{U}
//! Sorcery
//!
//! Replicate—Tap an untapped Horror you control. (When you cast this spell, copy it for each time
//! you paid its replicate cost. You may choose new targets for the copies.)
//! Exile target instant or sorcery card from a graveyard and copy it. You may cast the copy without
//! paying its mana cost.
//! Exile Psionic Ritual.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PsionicRitual
    .casting(&[CastingOption::replicate_paying(&[CostPart::tap_n(
        Filter::Subtype(Subtype::Horror),
        1,
    )])])
    .abilities(&[
        Ability::replicate(),
        Ability::spell()
            .target(&TargetSpec::graveyard_card(instant_or_sorcery()))
            .effect(&sequence(&[
                exile(target()),
                may_cast_copy_free(you(), those()),
                exile(this()),
            ])),
    ])
    .card();
