// Generated from the card store by `just card header`: notes go below the end marker.
//! Rubblebelt Maaka {3}{R}
//! Creature — Cat, 3/3
//!
//! Bloodrush — {R}, Discard this card: Target attacking creature gets +3/+3 until end of turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RubblebeltMaaka
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::DISCARD]))
            .in_hand()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(3, 3)],
                Duration::EndOfTurn,
            )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Bloodrush")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MAAKA: &str = Card::RubblebeltMaaka;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Rubblebelt Maaka's bloodrush gives an attacking creature +3/+3")
                .battlefield(P0, &[Prop::Vanilla, Card::Mountain])
                .hand(P0, &[MAAKA])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(Prop::Vanilla),
                    ME.activates(MAAKA, 0),
                    Resolve,
                    ME.pt(Prop::Vanilla, 5, 4),
                    ME.has(Zone::Graveyard, MAAKA, 1),
                ]),
        ];
}
