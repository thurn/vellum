// Generated from the card store by `just card header`: notes go below the end marker.
//! Outbreak {3}{B}
//! Sorcery
//!
//! You may discard a Swamp card rather than pay this spell's mana cost.
//! Choose a creature type. All creatures of that type get -1/-1 until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Outbreak
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_value(you(), ChosenKind::CreatureType),
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Chosen(ChosenKind::CreatureType),
            ])),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        ),
    ]))])
    .casting(&[CastingOption::alternative(
        ManaCost::NONE,
        &[CostPart::discard(Filter::Subtype(Subtype::Swamp))],
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Outbreak can be cast without mana by discarding a Swamp card")
                .interaction(&[Card::BloodCrypt])
                .hand(
                    P0,
                    &[Card::Outbreak, Card::Swamp, Card::BloodCrypt, Card::Plains],
                )
                .battlefield(P1, &[Card::GrizzlyBears])
                .actions(&[
                    Action::Cast {
                        player: P0,
                        card: Card::Outbreak,
                        face: FaceIx::FRONT,
                        costs: Castings::only(0),
                    },
                    ME.picks(Card::Swamp),
                    ME.chooses_named("Bear"),
                    ME.has(Zone::Graveyard, Card::Swamp, 1),
                    ME.has(Zone::Hand, Card::BloodCrypt, 1),
                    ME.has(Zone::Hand, Card::Plains, 1),
                    THEM.pt(Card::GrizzlyBears, 1, 1),
                ]),
        ];
}
