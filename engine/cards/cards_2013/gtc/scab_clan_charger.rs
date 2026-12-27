// Generated from the card store by `just card header`: notes go below the end marker.
//! Scab-Clan Charger {3}{G}
//! Creature — Centaur Warrior, 2/4
//!
//! Bloodrush — {1}{G}, Discard this card: Target attacking creature gets +2/+4 until end of turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScabClanCharger
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{G}"), &[CostPart::DISCARD]))
            .in_hand()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 4)],
                Duration::EndOfTurn,
            )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Bloodrush")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD: &str = Card::ScabClanCharger;
    const BEARS: &str = Card::BalduvianBears;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Scab-Clan Charger's bloodrush pumps an attacking Balduvian Bears")
                .interaction(&[BEARS])
                .battlefield(P0, &[BEARS, Card::Forest, Card::Forest])
                .hand(P0, &[CARD])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(BEARS),
                    ME.activates(CARD, 0),
                    Resolve,
                    ME.pt(BEARS, 4, 6),
                    ME.has(Zone::Graveyard, CARD, 1),
                ]),
        ];
}
