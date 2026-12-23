// Generated from the card store by `just card header`: notes go below the end marker.
//! Kodama's Might {G}
//! Instant — Arcane
//!
//! Target creature gets +2/+2 until end of turn.
//! Splice onto Arcane {G} (As you cast an Arcane spell, you may reveal this card from your hand and
//! pay its splice cost. If you do, add this card's effects to that spell.)
// End of the generated card header.

use crate::prelude::*;
static ARCANE: Filter = Filter::SubtypeWord(vellum_card::SubtypeWord::new(Subtype::Arcane));

pub static CARD: CardDef = Printed::KodamasMight
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
        Ability::splice_onto(&ARCANE, mana("{G}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPLICED: &str = Card::KodamasMight;
    const RAY: &str = Card::GlacialRay;
    const CREATURE: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Kodama's Might spliced onto Glacial Ray pumps its target")
                .interaction(&[RAY])
                .battlefield(
                    P0,
                    &[Card::Mountain, Card::Mountain, Card::Forest, CREATURE],
                )
                .hand(P0, &[RAY, SPLICED])
                .actions(&[
                    ME.casts(RAY),
                    ME.picks_up_to(SPLICED),
                    ME.targets_player(THEM),
                    Resolve,
                    THEM.life(18),
                    ME.has(Zone::Hand, SPLICED, 1),
                    ME.pt(CREATURE, 4, 4),
                ]),
        ];
}
