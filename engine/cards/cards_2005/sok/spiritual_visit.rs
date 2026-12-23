// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiritual Visit {W}
//! Instant — Arcane
//!
//! Create a 1/1 colorless Spirit creature token.
//! Splice onto Arcane {W} (As you cast an Arcane spell, you may reveal this card from your hand and
//! pay its splice cost. If you do, add this card's effects to that spell.)
// End of the generated card header.

use crate::prelude::*;
// Token printings as made by: Spiritual Visit
static ARCANE: Filter = Filter::SubtypeWord(vellum_card::SubtypeWord::new(Subtype::Arcane));
static SPIRIT: CardDef = Token::SpiritTokenC11.card();

pub static CARD: CardDef = Printed::SpiritualVisit
    .abilities(&[
        Ability::spell().effect(&create_tokens(you(), &SPIRIT, 1)),
        Ability::splice_onto(&ARCANE, mana("{W}")),
    ])
    .card()
    .creating(&[&SPIRIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPLICED: &str = Card::SpiritualVisit;
    const RAY: &str = Card::GlacialRay;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Spiritual Visit spliced onto Glacial Ray makes a Spirit")
                .interaction(&[RAY])
                .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::Plains])
                .hand(P0, &[RAY, SPLICED])
                .actions(&[
                    ME.casts(RAY),
                    ME.picks_up_to(SPLICED),
                    ME.targets_player(THEM),
                    Resolve,
                    THEM.life(18),
                    ME.has(Zone::Hand, SPLICED, 1),
                    ME.controls("Spirit Token", 1),
                ]),
        ];
}
