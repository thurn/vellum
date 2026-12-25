// Generated from the card store by `just card header`: notes go below the end marker.
//! Kylox's Voltstrider {1}{U}{R}
//! Artifact — Vehicle, 4/4
//!
//! Collect evidence 6: This Vehicle becomes an artifact creature until end of turn.
//! Whenever this Vehicle attacks, you may cast an instant or sorcery spell from among cards exiled
//! with it. If that spell would be put into a graveyard, put it on the bottom of its owner's
//! library instead.
//! Crew 2
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An instant or sorcery spell from among cards exiled with it".
const EXILED_SPELLS: Objects = Objects::Matching(
    &Objects::ExiledWithThis,
    Filter::Types(Types::INSTANT.union(Types::SORCERY)),
);

pub static CARD: CardDef = Printed::KyloxsVoltstrider
    .abilities(&[
        Ability::activated(Cost::collect_evidence(6)).effect(&modify(
            this(),
            &[Modification::AddTypes(
                Types::ARTIFACT.union(Types::CREATURE),
            )],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::ATTACKS).effect(&may_cast_on(
            you(),
            EXILED_SPELLS,
            &CastTerms::PLAIN.bottomed_instead(),
        )),
        Ability::crew(2),
    ])
    .card();
