// Generated from the card store by `just card header`: notes go below the end marker.
//! Hideous Laughter {2}{B}{B}
//! Instant — Arcane
//!
//! All creatures get -2/-2 until end of turn.
//! Splice onto Arcane {3}{B}{B} (As you cast an Arcane spell, you may reveal this card from your
//! hand and pay its splice cost. If you do, add this card's effects to that spell.)
// End of the generated card header.

use crate::prelude::*;
static ARCANE: Filter = Filter::SubtypeWord(vellum_card::SubtypeWord::new(Subtype::Arcane));

pub static CARD: CardDef = Printed::HideousLaughter
    .abilities(&[
        Ability::spell().effect(&modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        )),
        Ability::splice_onto(&ARCANE, mana("{3}{B}{B}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPLICED: &str = Card::HideousLaughter;
    const RAY: &str = Card::GlacialRay;
    const CREATURE: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Hideous Laughter spliced onto Glacial Ray shrinks every creature")
                .interaction(&[RAY])
                .battlefield(
                    P0,
                    &[
                        Card::Mountain,
                        Card::Mountain,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                    ],
                )
                .hand(P0, &[RAY, SPLICED])
                .battlefield(P1, &[CREATURE])
                .actions(&[
                    ME.casts(RAY),
                    ME.picks_up_to(SPLICED),
                    ME.targets_player(THEM),
                    Resolve,
                    THEM.life(18),
                    ME.has(Zone::Hand, SPLICED, 1),
                    THEM.controls(CREATURE, 0),
                ]),
        ];
}
