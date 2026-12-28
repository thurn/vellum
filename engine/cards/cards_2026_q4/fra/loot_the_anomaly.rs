// Generated from the card store by `just card header`: notes go below the end marker.
//! Loot, the Anomaly {2}{B}
//! Legendary Creature — Beast Horror, -2/4
//!
//! If Loot's power is negative, he assigns combat damage as though his power were positive.
//! Threshold — Sacrifice another creature or planeswalker: Loot gets -2/-0 until end of turn.
//! Activate only if there are seven or more cards in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LootTheAnomaly
    .abilities(&[
        Ability::rule_change(&assigns_combat_damage(
            Objects::This,
            Assigns::PositivePower,
        )),
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_another(
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        )]))
        .only_if(&Condition::Compare(
            Amount::Count(&graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(7),
        ))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(-2, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LOOT: &str = Card::LootTheAnomaly;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Loot at -4 power deals 4 combat damage and keeps his negative power")
                .battlefield(P0, &[LOOT, BEARS])
                .graveyard(P0, &[Card::Swamp; 7])
                .library(P0, &[Card::Swamp])
                .library(P1, &[Card::Swamp])
                .actions(&[
                    ME.pt(LOOT, -2, 4),
                    ME.activates(LOOT, 1),
                    Resolve,
                    ME.has(Zone::Graveyard, BEARS, 1),
                    ME.pt(LOOT, -4, 4),
                    ME.passes(),
                    ME.attacks_with(LOOT),
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(16),
                    ME.life(20),
                ]),
        ];
}
