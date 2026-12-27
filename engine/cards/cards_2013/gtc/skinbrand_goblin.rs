// Generated from the card store by `just card header`: notes go below the end marker.
//! Skinbrand Goblin {1}{R}
//! Creature — Goblin Warrior, 2/1
//!
//! Bloodrush — {R}, Discard this card: Target attacking creature gets +2/+1 until end of turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkinbrandGoblin
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::DISCARD]))
            .in_hand()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 1)],
                Duration::EndOfTurn,
            )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Bloodrush")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD: &str = Card::SkinbrandGoblin;
    const BEARS: &str = Card::BalduvianBears;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Skinbrand Goblin's bloodrush pumps an attacking Balduvian Bears")
                .interaction(&[BEARS])
                .battlefield(P0, &[BEARS, Card::Mountain])
                .hand(P0, &[CARD])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(BEARS),
                    ME.activates(CARD, 0),
                    Resolve,
                    ME.pt(BEARS, 4, 3),
                    ME.has(Zone::Graveyard, CARD, 1),
                ]),
        ];
}
