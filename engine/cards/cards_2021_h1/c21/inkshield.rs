// Generated from the card store by `just card header`: notes go below the end marker.
//! Inkshield {3}{W}{B}
//! Instant
//!
//! Prevent all combat damage that would be dealt to you this turn. For each 1 damage prevented this
//! way, create a 2/1 white and black Inkling creature token with flying.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static INKLING: CardDef = Token::InklingToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::Inkshield
    .abilities(&[
        Ability::spell().effect(&Effect::Damage(DamageInstruction::PreventDamage {
            to: Recipients::Players(Players::You),
            prevention: Prevention::All,
            from: None,
            side: PreventSide::To,
            combat_only: true,
            then: Some(AbilityIx::new(1)),
        })),
        Ability::replacing(&Replacement::IF_PREVENTED).effect(&create_tokens_arriving(
            you(),
            &INKLING,
            Amount::Carried,
            Arrival::NONE,
        )),
    ])
    .card()
    .creating(&[&INKLING]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const INKSHIELD: &str = Card::Inkshield;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Inkshield prevents combat damage and creates that many Inklings")
            .at(1, P1, TurnStep::PrecombatMain)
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
            .battlefield(P1, &[Prop::GreenWhiteCreature])
            .hand(P0, &[INKSHIELD])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.passes(),
                THEM.attacks_with(Prop::GreenWhiteCreature),
                ME.casts(INKSHIELD),
                advance_to(1, TurnStep::EndOfCombat),
                ME.life(20),
                ME.controls(Token::InklingToken.name, 3),
            ]),
        Scenario::new("Inkshield does not prevent noncombat damage")
            .interaction(&[BOLT])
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
            .battlefield(P1, &[Card::Mountain])
            .hand(P0, &[INKSHIELD])
            .hand(P1, &[BOLT])
            .actions(&[
                ME.casts(INKSHIELD),
                Resolve,
                ME.passes(),
                THEM.casts(BOLT),
                THEM.targets_player(ME),
                ME.life(17),
                ME.controls(Token::InklingToken.name, 0),
            ]),
    ];
}
