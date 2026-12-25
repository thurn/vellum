// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirrodin Avenged {B}
//! Instant
//!
//! Destroy target creature that was dealt damage this turn.
//! Draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirrodinAvenged
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::DealtDamageThisTurn,
        ])))
        .effect(&sequence(&[destroy(target()), draw(you(), 1)]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Mirrodin Avenged destroys a creature that survived combat damage")
                .battlefield(P0, &[Prop::GreenCreature, Card::Swamp])
                .battlefield(P1, &[Prop::GreenWhiteCreature])
                .hand(P0, &[Card::MirrodinAvenged])
                .library(P0, &[Card::Island])
                .library(P1, &[Card::Island])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(Prop::GreenCreature),
                    THEM.chooses(DecisionKind::Blocker, Prop::GreenWhiteCreature),
                    advance_to(1, TurnStep::EndOfCombat),
                    ME.casts(Card::MirrodinAvenged),
                    Resolve,
                    THEM.has(Zone::Graveyard, Prop::GreenWhiteCreature, 1),
                    ME.has_cards(Zone::Hand, 1),
                ]),
        ];
}
