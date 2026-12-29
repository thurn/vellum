// Generated from the card store by `just card header`: notes go below the end marker.
//! Dream Halls {3}{U}{U}
//! Enchantment
//!
//! Rather than pay the mana cost for a spell, its controller may discard a card that shares a color
//! with that spell.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreamHalls
    .abilities(&[Ability::rule_change(&RuleChange::discard_instead(
        Players::EachPlayer,
        Filter::Any,
        &[CostPart::discard(Filter::SharesColorWithThis)],
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DREAM_HALLS: &str = Card::DreamHalls;
    const BLAZE: &str = Card::Blaze;
    const BOLT: &str = Card::LightningBolt;
    const CAPSIZE: &str = Card::Capsize;

    /// P0 casts `card` by discarding.
    const fn discarding_for(card: &'static str) -> Action {
        Action::Cast {
            player: P0,
            card,
            face: FaceIx::FRONT,
            costs: Castings::NONE.with_keyed(2),
        }
    }

    const fn can_cast(card: &'static str, available: bool) -> Action {
        Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Hand,
            card,
            available,
        })
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Dream Halls lets you cast a spell by discarding a card of its color")
            .permanents(P0, &[Permanent::new(DREAM_HALLS)])
            .hand(P0, &[Prop::Vanilla, Prop::Instant])
            .actions(&[
                discarding_for(Prop::Vanilla),
                Resolve,
                ME.controls(Prop::Vanilla, 1),
                ME.has(Zone::Graveyard, Prop::Instant, 1),
            ]),
        Scenario::new("Dream Halls lets an opponent cast a spell by discarding too")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[DREAM_HALLS])
            .hand(P1, &[Prop::Vanilla, Prop::Instant])
            .actions(&[
                Action::Cast {
                    player: P1,
                    card: Prop::Vanilla,
                    face: FaceIx::FRONT,
                    costs: Castings::NONE.with_keyed(2),
                },
                Resolve,
                THEM.controls(Prop::Vanilla, 1),
                THEM.has(Zone::Graveyard, Prop::Instant, 1),
            ]),
        Scenario::new("Dream Halls takes neither a colorless card nor one of another color")
            .battlefield(P0, &[DREAM_HALLS])
            .hand(
                P0,
                &[Prop::Vanilla, Prop::GreenCreature, Prop::ColorlessCreature],
            )
            .actions(&[
                can_cast(Prop::Vanilla, false),
                can_cast(Prop::GreenCreature, false),
            ]),
        // X is 0 (CR 107.3b), so the target is the first thing asked.
        Scenario::new("Blaze cast with Dream Halls has an X of 0")
            .interaction(&[BLAZE, BOLT])
            .battlefield(P0, &[DREAM_HALLS])
            .hand(P0, &[BLAZE, BOLT])
            .actions(&[
                discarding_for(BLAZE),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(20),
                ME.has(Zone::Graveyard, BOLT, 1),
            ]),
        Scenario::new("Capsize cast with Dream Halls still pays its buyback")
            .interaction(&[CAPSIZE])
            .battlefield(P0, &[DREAM_HALLS, Card::Island, Card::Island, Card::Island])
            .hand(P0, &[CAPSIZE, Prop::Instant])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: CAPSIZE,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0).with_keyed(2),
                },
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.has(Zone::Hand, Prop::Vanilla, 1),
                ME.has(Zone::Hand, CAPSIZE, 1),
                ME.has(Zone::Graveyard, Prop::Instant, 1),
                ME.tapped(Card::Island, 3),
            ]),
    ];
}
