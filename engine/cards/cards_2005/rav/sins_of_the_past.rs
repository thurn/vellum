// Generated from the card store by `just card header`: notes go below the end marker.
//! Sins of the Past {4}{B}{B}
//! Sorcery
//!
//! Until end of turn, you may cast target instant or sorcery card from your graveyard without
//! paying its mana cost. If that spell would be put into your graveyard, exile it instead. Exile
//! Sins of the Past.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SinsOfThePast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            instant_or_sorcery(),
            yours(),
        ])))
        .effect(&sequence(&[
            permit_cast(
                you(),
                target(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.free().exiled_instead(),
            ),
            exile(this()),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Blaze cast through Sins of the Past has X of 0 and is exiled")
                .interaction(&[Card::Blaze])
                .hand(P0, &[Card::SinsOfThePast])
                .graveyard(P0, &[Card::Blaze])
                .battlefield(P0, &[Card::Swamp; 6])
                .at(3, P0, TurnStep::PrecombatMain)
                .actions(&[
                    ME.casts(Card::SinsOfThePast),
                    Resolve,
                    ME.casts(Card::Blaze),
                    ME.targets_player(THEM),
                    Resolve,
                    THEM.life(20),
                    ME.has(Zone::Exile, Card::Blaze, 1),
                    ME.has(Zone::Exile, Card::SinsOfThePast, 1),
                ]),
        ];
}
