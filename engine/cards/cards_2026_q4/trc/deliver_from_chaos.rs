// Generated from the card store by `just card header`: notes go below the end marker.
//! Deliver from Chaos {3}{W}{B}
//! Instant
//!
//! Exile target artifact or creature. Create X 1/1 colorless Borg artifact creature tokens, where X
//! is that permanent's mana value.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Deliver from Chaos
static BORG: CardDef = Token::BorgToken.card();

pub static CARD: CardDef = Printed::DeliverFromChaos
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
        ))
        .effect(&sequence(&[
            exile(target()),
            create_tokens_arriving(you(), &BORG, Amount::ManaValue(target()), Arrival::NONE),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Permanent))])])
    .card()
    .creating(&[&BORG]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The tokens count the exiled creature's mana value, 4.
        Scenario::new("exiles Juggernaut for four Borg")
            .interaction(&[Card::Juggernaut])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .battlefield(P1, &[Card::Juggernaut])
            .hand(P0, &[Card::DeliverFromChaos])
            .actions(&[
                ME.casts(Card::DeliverFromChaos),
                Resolve,
                ME.controls(Token::BorgToken.name, 4),
                THEM.has(Zone::Exile, Card::Juggernaut, 1),
            ]),
    ];
}
