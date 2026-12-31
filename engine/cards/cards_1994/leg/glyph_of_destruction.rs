// Generated from the card store by `just card header`: notes go below the end marker.
//! Glyph of Destruction {R}
//! Instant
//!
//! Target blocking Wall you control gets +10/+0 until end of combat. Prevent all damage that would
//! be dealt to it this turn. Destroy it at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlyphOfDestruction
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Subtype(Subtype::Wall),
                Filter::Blocking,
                Filter::Whose(&Players::You),
            ])))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(10, 0)],
                    Duration::EndOfCombat,
                ),
                prevent_all_damage(target()),
                delay_with(1, target()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&destroy(carried_object())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The 0/2 Wall takes no damage from the 3/3 it blocks and deals it 10. The bonus ends
        // with combat, and the Wall is destroyed at the next end step.
        Scenario::new("Glyph of Destruction's Wall survives combat and dies at the end step")
            .interaction(&[Card::WallOfCorpses])
            // The attacking player holds an instant, so that the game waits for them.
            .battlefield(P0, &[Prop::GreenWhiteCreature, Card::Island, Card::Island])
            .hand(P0, &[Prop::Instant])
            .battlefield(P1, &[Card::WallOfCorpses, Card::Mountain])
            .hand(P1, &[Card::GlyphOfDestruction])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(Prop::GreenWhiteCreature),
                THEM.chooses(DecisionKind::Blocker, Card::WallOfCorpses),
                advance_to(1, TurnStep::DeclareBlockers),
                ME.passes(),
                THEM.casts(Card::GlyphOfDestruction),
                Resolve,
                THEM.pt(Card::WallOfCorpses, 10, 2),
                advance_to(1, TurnStep::PostcombatMain),
                ME.has(Zone::Graveyard, Prop::GreenWhiteCreature, 1),
                THEM.pt(Card::WallOfCorpses, 0, 2),
                advance_to(2, TurnStep::Upkeep),
                THEM.has(Zone::Graveyard, Card::WallOfCorpses, 1),
            ]),
    ];
}
