// Generated from the card store by `just card header`: notes go below the end marker.
//! Galadhrim Brigade {2}{G}
//! Creature — Elf Soldier, 2/2
//!
//! Squad {1}{G} (As an additional cost to cast this spell, you may pay {1}{G} any number of times.
//! When this creature enters, create that many tokens that are copies of it.)
//! Other Elves you control get +1/+1.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GaladhrimBrigade
    .casting(&[CastingOption::squad(mana("{1}{G}"))])
    .abilities(&[
        Ability::SQUAD,
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Elf),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BRIGADE: &str = Card::GaladhrimBrigade;

    pub const SCENARIOS: &[Scenario] = &[
        // Paying squad twice produces three Brigades, each 4/4 from the others' anthems.
        Scenario::new("Galadhrim Brigade with squad paid twice is three 4/4s")
            .battlefield(P0, &[Card::Forest; 7])
            .hand(P0, &[BRIGADE])
            .actions(&[
                ME.casts(BRIGADE),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                ME.tapped(Card::Forest, 7),
                Resolve,
                Resolve,
                ME.controls(BRIGADE, 3),
                ME.pt(BRIGADE, 4, 4),
                ME.token_pt(BRIGADE, 4, 4),
            ]),
        // Countered, the Brigade never enters, so no squad trigger makes tokens.
        Scenario::new("Countered Galadhrim Brigade makes no tokens")
            .battlefield(P0, &[Card::Forest; 7])
            .battlefield(P1, &[Card::Island, Card::Island])
            .hand(P0, &[BRIGADE])
            .hand(P1, &[Card::Counterspell])
            .actions(&[
                ME.casts(BRIGADE),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
                THEM.casts(Card::Counterspell),
                ME.controls(BRIGADE, 0),
                ME.has(Zone::Graveyard, BRIGADE, 1),
            ]),
        // Squad tokens enter without being cast, so they trigger no cast abilities.
        Scenario::new("Galadhrim Brigade squad tokens trigger no cast ability")
            .interaction(&[Card::BasilicaScreecher])
            .battlefield(
                P0,
                &[
                    Card::BasilicaScreecher,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[BRIGADE])
            .actions(&[
                ME.casts(BRIGADE),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                Resolve,
                ME.yes(),
                THEM.life(19),
                ME.life(21),
                Resolve,
                Resolve,
                ME.controls(BRIGADE, 2),
                ME.pt(BRIGADE, 3, 3),
                THEM.life(19),
                ME.life(21),
            ]),
        // "Other Elves you control" does not boost an opponent's Elf.
        Scenario::new("Galadhrim Brigade does not boost an opponent's Elf")
            .interaction(&[Card::ElvishMystic])
            .battlefield(P0, &[BRIGADE])
            .battlefield(P1, &[Card::ElvishMystic])
            .actions(&[THEM.pt(Card::ElvishMystic, 1, 1)]),
    ];
}
