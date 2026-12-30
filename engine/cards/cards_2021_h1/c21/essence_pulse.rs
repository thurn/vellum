// Generated from the card store by `just card header`: notes go below the end marker.
//! Essence Pulse {3}{B}
//! Sorcery
//!
//! You gain 2 life. Each creature gets -X/-X until end of turn, where X is the amount of life you
//! gained this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EssencePulse
    .abilities(&[Ability::spell().where_x().effect(&sequence(&[
        gain_life(you(), 2),
        modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::minus_pt_by(
                &Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
                &Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
            )],
            Duration::EndOfTurn,
        ),
    ]))])
    .wordings(&[Wording::of(0).says_each()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PULSE: &str = Card::EssencePulse;
    const SWAMP: &str = Card::Swamp;
    const BEAR: &str = Prop::GreenCreature;
    const WOLF: &str = Prop::GreenWhiteCreature;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The life it gains counts, and every player's creatures shrink")
            .hand(P0, &[PULSE])
            .battlefield(P0, &[BEAR, SWAMP, SWAMP, SWAMP, SWAMP])
            .battlefield(P1, &[BEAR, WOLF])
            .actions(&[
                ME.casts(PULSE),
                Resolve,
                ME.life(22),
                ME.has(Zone::Graveyard, BEAR, 1),
                THEM.has(Zone::Graveyard, BEAR, 1),
                THEM.pt(WOLF, 1, 1),
            ]),
        Scenario::new("A second one shrinks by all the life gained this turn")
            .hand(P0, &[PULSE, PULSE])
            .battlefield(
                P0,
                &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP],
            )
            .battlefield(P1, &[WOLF])
            .actions(&[
                ME.casts(PULSE),
                Resolve,
                THEM.pt(WOLF, 1, 1),
                ME.casts(PULSE),
                Resolve,
                ME.life(24),
                THEM.has(Zone::Graveyard, WOLF, 1),
            ]),
        Scenario::new("Cast by the other player, their life is what counts")
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P1, &[PULSE])
            .battlefield(P0, &[WOLF])
            .battlefield(P1, &[SWAMP, SWAMP, SWAMP, SWAMP])
            .actions(&[THEM.casts(PULSE), Resolve, THEM.life(22), ME.pt(WOLF, 1, 1)]),
    ];
}
