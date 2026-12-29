// Generated from the card store by `just card header`: notes go below the end marker.
//! Saproling Symbiosis {3}{G}
//! Sorcery
//!
//! You may cast this spell as though it had flash if you pay {2} more to cast it. (You may cast it
//! any time you could cast an instant.)
//! Create a 1/1 green Saproling creature token for each creature you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::SaprolingSymbiosis
    .casting(&[CastingOption::AdditionalForFlash {
        cost: mana("{2}"),
        parts: &[],
    }])
    .abilities(&[Ability::spell().effect(&create_tokens_arriving(
        you(),
        &SAPROLING,
        Amount::Count(&permanents(creature_you_control())),
        Arrival::NONE,
    ))])
    .card()
    .creating(&[&SAPROLING]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SYMBIOSIS: &str = Card::SaprolingSymbiosis;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Saproling Symbiosis costs {2} more on the other player's turn")
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P0, &[SYMBIOSIS])
            .battlefield(P0, &[Card::Forest; 6])
            .permanents(
                P0,
                &[Permanent::new(Prop::Vanilla), Permanent::new(Prop::Flier)],
            )
            // The other player can still act, so the turn doesn't move on before the end is compared.
            .battlefield(P1, &[Prop::Vanilla, Card::Island, Card::Island])
            .hand(P1, &[Prop::Instant])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: SYMBIOSIS,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                ME.tapped(Card::Forest, 6),
                Resolve,
                ME.controls(Token::SaprolingToken.name, 2),
                THEM.controls(Token::SaprolingToken.name, 0),
            ]),
        Scenario::new("Saproling Symbiosis costs only {3}{G} in its caster's main phase")
            .hand(P0, &[SYMBIOSIS])
            .battlefield(P0, &[Card::Forest; 6])
            .permanents(P0, &[Permanent::new(Prop::Vanilla)])
            .actions(&[
                ME.casts(SYMBIOSIS),
                ME.tapped(Card::Forest, 4),
                Resolve,
                ME.controls(Token::SaprolingToken.name, 1),
            ]),
    ];
}
