// Generated from the card store by `just card header`: notes go below the end marker.
//! Scorchwalker {3}{R}
//! Creature — Elemental, 5/1
//!
//! Bloodrush — {1}{R}{R}, Discard this card: Target attacking creature gets +5/+1 until end of
//! turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Scorchwalker
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{R}{R}"), &[CostPart::DISCARD]))
            .in_hand()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(5, 1)],
                Duration::EndOfTurn,
            )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Bloodrush")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD: &str = Card::Scorchwalker;
    const BEARS: &str = Card::BalduvianBears;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Scorchwalker's bloodrush pumps an attacking Balduvian Bears")
                .interaction(&[BEARS])
                .battlefield(P0, &[BEARS, Card::Mountain, Card::Mountain, Card::Mountain])
                .hand(P0, &[CARD])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(BEARS),
                    ME.activates(CARD, 0),
                    Resolve,
                    ME.pt(BEARS, 7, 3),
                    ME.has(Zone::Graveyard, CARD, 1),
                ]),
        ];
}
