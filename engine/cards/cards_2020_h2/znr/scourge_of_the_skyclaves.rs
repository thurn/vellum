// Generated from the card store by `just card header`: notes go below the end marker.
//! Scourge of the Skyclaves {1}{B}
//! Creature — Demon, */*
//!
//! Kicker {4}{B}
//! When you cast this spell, if it was kicked, each player loses half their life, rounded up.
//! Scourge of the Skyclaves's power and toughness are each equal to 20 minus the highest life total
//! among players.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SIZE: Amount = Amount::Difference(
    &Amount::Fixed(20),
    &Amount::Most(Players::EachPlayer, &Amount::Life(Players::You)),
);

pub static CARD: CardDef = Printed::ScourgeOfTheSkyclaves
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .only_if(&Condition::Paid(CastingKind::Kicker))
            .effect(&for_each_player(
                each_player(),
                &Effect::LoseLife {
                    player: that_player(),
                    amount: Amount::Half {
                        of: &Amount::Life(Players::ThatPlayer),
                        round_up: true,
                    },
                },
            )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&SIZE, &SIZE)],
        }),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{4}{B}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SCOURGE: &str = Card::ScourgeOfTheSkyclaves;

    pub const SCENARIOS: &[Scenario] = &[
        // The highest life total is 25, so both numbers are -5 in a hand (CR 604.3).
        Scenario::new("Scourge of the Skyclaves is negative above 20 life")
            .life(P0, 25)
            .life(P1, 12)
            .hand(P0, &[SCOURGE, Card::Swamp])
            .actions(&[ME.pt_in(Zone::Hand, SCOURGE, -5, -5)]),
        Scenario::new("Scourge of the Skyclaves counts every player's life")
            .life(P0, 7)
            .life(P1, 15)
            .battlefield(P0, &[SCOURGE])
            .hand(P0, &[Card::Swamp])
            .actions(&[ME.pt(SCOURGE, 5, 5)]),
        // The cast trigger resolves first: 25 life becomes 12 and 9 becomes 4, each player
        // losing half rounded up, and the Demon arrives 8/8.
        Scenario::new("kicked Scourge of the Skyclaves halves life before it arrives")
            .life(P0, 25)
            .life(P1, 9)
            .battlefield(P0, &[Card::Swamp; 7])
            .hand(P0, &[SCOURGE])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: SCOURGE,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                Resolve,
                ME.life(12),
                THEM.life(4),
                Resolve,
                ME.pt(SCOURGE, 8, 8),
            ]),
        // The trigger is independent of the spell: countering the spell leaves it.
        Scenario::new("a countered Scourge of the Skyclaves still halves life")
            .battlefield(P0, &[Card::Swamp; 7])
            .battlefield(P1, &[Card::Island; 2])
            .hand(P0, &[SCOURGE])
            .hand(P1, &[Card::Counterspell])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: SCOURGE,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                THEM.casts(Card::Counterspell),
                Resolve,
                ME.life(10),
                THEM.life(10),
                ME.has(Zone::Graveyard, SCOURGE, 1),
            ]),
    ];
}
