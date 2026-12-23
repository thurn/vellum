// Generated from the card store by `just card header`: notes go below the end marker.
//! Soulless Revival {1}{B}
//! Instant — Arcane
//!
//! Return target creature card from your graveyard to your hand.
//! Splice onto Arcane {1}{B} (As you cast an Arcane spell, you may reveal this card from your hand
//! and pay its splice cost. If you do, add this card's effects to that spell.)
// End of the generated card header.

use crate::prelude::*;
static ARCANE: Filter = Filter::SubtypeWord(vellum_card::SubtypeWord::new(Subtype::Arcane));

pub static CARD: CardDef = Printed::SoullessRevival
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
        Ability::splice_onto(&ARCANE, mana("{1}{B}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPLICED: &str = Card::SoullessRevival;
    const RAY: &str = Card::GlacialRay;
    const CREATURE: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Soulless Revival spliced onto Glacial Ray returns a creature card")
                .interaction(&[RAY])
                .battlefield(
                    P0,
                    &[Card::Mountain, Card::Mountain, Card::Swamp, Card::Swamp],
                )
                .hand(P0, &[RAY, SPLICED])
                .graveyard(P0, &[CREATURE])
                .actions(&[
                    ME.casts(RAY),
                    ME.picks_up_to(SPLICED),
                    ME.targets_player(THEM),
                    Resolve,
                    THEM.life(18),
                    ME.has(Zone::Hand, SPLICED, 1),
                    ME.has(Zone::Hand, CREATURE, 1),
                ]),
        ];
}
