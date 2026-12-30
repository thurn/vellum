// Generated from the card store by `just card header`: notes go below the end marker.
//! Sevinne, the Chronoclasm {2}{U}{R}{W}
//! Legendary Creature — Human Wizard, 2/2
//!
//! Prevent all damage that would be dealt to Sevinne.
//! Whenever you cast your first instant or sorcery spell from your graveyard each turn, copy that
//! spell. You may choose new targets for the copy.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

/// "Your first instant or sorcery spell from your graveyard": your graveyard holds only
/// cards you own, so a spell cast from another player's graveyard is not one.
const INSTANT_OR_SORCERY_FROM_GRAVEYARD: Filter = Filter::All(&[
    instant_or_sorcery(),
    Filter::CastFrom(Zone::Graveyard),
    Filter::Owned(&Players::You),
]);

pub static CARD: CardDef = Printed::SevinneTheChronoclasm
    .abilities(&[
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                source: Filter::Any,
                to: Some(Recipients::Permanents(Objects::This)),
                combat: None,
            }),
            rewrite: Rewrite::PreventAll,
        }),
        Ability::triggered(
            &const {
                Trigger::casts(Players::You, INSTANT_OR_SORCERY_FROM_GRAVEYARD)
                    .numbered(CastNumber::ByCasterMatching(1))
            },
        )
        .effect(&copy_spell(Objects::TriggeredOn)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SEVINNE: &str = Card::SevinneTheChronoclasm;
    const PLUNDER: &str = Card::MemoryPlunder;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Sevinne doesn't copy a spell cast from an opponent's graveyard")
                .interaction(&[PLUNDER, BOLT])
                .battlefield(
                    P0,
                    &[
                        SEVINNE,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .hand(P0, &[PLUNDER])
                .graveyard(P1, &[BOLT])
                .actions(&[
                    ME.casts(PLUNDER),
                    Resolve,
                    ME.chooses(DecisionKind::CastOffer, BOLT),
                    ME.targets_player(THEM),
                    stack(1),
                    Resolve,
                    THEM.life(17),
                ]),
        ];
}
