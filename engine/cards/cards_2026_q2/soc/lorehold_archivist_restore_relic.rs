// Generated from the card store by `just card header`: notes go below the end marker.
//! Lorehold Archivist {1}{R}{W}
//! Creature — Dwarf Artificer, 3/2
//!
//! First strike
//! At the beginning of your upkeep, if there are three or more artifact and/or creature cards in
//! your graveyard, this creature becomes prepared. (While it's prepared, you may cast a copy of its
//! spell. Doing so unprepares it.)
//!
//! Restore Relic {2}{R}{W}
//! Sorcery
//!
//! Exile target artifact or creature card from your graveyard. Create a token that's a copy of it.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::LoreholdArchivistRestoreRelic,
    PrintedShape::LoreholdArchivist,
    &[
        Printed::LoreholdArchivist
            .keywords(Keywords::FIRST_STRIKE)
            .abilities(&[
                Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                    .only_if(&Condition::Compare(
                        Amount::Count(&cards_in(
                            Zone::Graveyard,
                            &you(),
                            Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                        )),
                        Comparison::AtLeast,
                        Amount::Fixed(3),
                    ))
                    .effect(&Effect::SetPrepared {
                        objects: this(),
                        prepared: true,
                    }),
            ]),
        Printed::RestoreRelic.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&sequence(&[exile(target()), create_copy(you(), those())]))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
