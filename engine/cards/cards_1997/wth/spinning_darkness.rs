// Generated from the card store by `just card header`: notes go below the end marker.
//! Spinning Darkness {4}{B}{B}
//! Instant
//!
//! You may exile the top three black cards of your graveyard rather than pay this spell's mana
//! cost.
//! Spinning Darkness deals 3 damage to target nonblack creature. You gain 3 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpinningDarkness
    .casting(&[CastingOption::Alternative {
        cost: ManaCost::NONE,
        parts: &[CostPart::ExileTopOfGraveyard {
            count: 3,
            filter: Filter::Colors(Colors::BLACK),
        }],
        condition: None,
    }])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
            ]),
        ))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
            gain_life(you(), 3),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::SpinningDarkness;
    const BLACK: &str = Card::ZombieScavengers;

    /// The spell cast for three black cards of the graveyard.
    const WITHOUT_MANA: Action = Action::Cast {
        player: P0,
        card: SPELL,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Spinning Darkness exiles the top three black cards, passing over others")
            .interaction(&[BLACK, Card::Necratog])
            .hand(P0, &[SPELL])
            .battlefield(P1, &[Prop::Vanilla])
            .graveyard(
                P0,
                &[
                    Card::Island,
                    BLACK,
                    BLACK,
                    Card::Swamp,
                    BLACK,
                    Card::Necratog,
                ],
            )
            .actions(&[
                WITHOUT_MANA,
                ME.has(Zone::Exile, BLACK, 3),
                ME.has(Zone::Graveyard, Card::Necratog, 1),
                ME.has(Zone::Graveyard, Card::Swamp, 1),
                Resolve,
                THEM.controls(Prop::Vanilla, 0),
                ME.life(23),
            ]),
        Scenario::new("Spinning Darkness offers mana and its three black cards")
            .interaction(&[BLACK, Card::Necratog, Card::CirclingVultures])
            .hand(P0, &[SPELL])
            .battlefield(P0, &[Card::Swamp; 6])
            .battlefield(P1, &[Prop::Vanilla])
            .graveyard(
                P0,
                &[Card::Necratog, Card::Island, BLACK, Card::CirclingVultures],
            )
            .actions(&[
                WITHOUT_MANA,
                ME.has(Zone::Exile, Card::Necratog, 1),
                ME.has(Zone::Exile, BLACK, 1),
                ME.has(Zone::Exile, Card::CirclingVultures, 1),
                ME.has(Zone::Graveyard, Card::Island, 1),
                Resolve,
                THEM.controls(Prop::Vanilla, 0),
            ]),
    ];
}
