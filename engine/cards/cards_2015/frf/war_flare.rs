// Generated from the card store by `just card header`: notes go below the end marker.
//! War Flare {2}{R}{W}
//! Instant
//!
//! Creatures you control get +2/+1 until end of turn. Untap those creatures.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOURS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
]));

pub static CARD: CardDef = Printed::WarFlare
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(YOURS, &[Modification::ModifyPt(2, 1)], Duration::EndOfTurn),
        Effect::Untap(YOURS),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[

        Scenario::new("It untaps the attackers it pumps")
            .hand(P0, &[Card::WarFlare])
            .battlefield(
                P0,
                &[
                    Prop::GreenCreature,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .actions(&[
                ME.passes(),
                ME.passes(),
                ME.attacks_with(Prop::GreenCreature),
                ME.tapped(Prop::GreenCreature, 1),
                ME.casts(Card::WarFlare),
                Resolve,
                ME.tapped(Prop::GreenCreature, 0),
                ME.pt(Prop::GreenCreature, 4, 3),
            ]),
    ];
}
