// Generated from the card store by `just card header`: notes go below the end marker.
//! Champion of Stray Souls {4}{B}{B}
//! Creature — Skeleton Warrior, 4/4
//!
//! {3}{B}{B}, {T}, Sacrifice X other creatures: Return X target creature cards from your graveyard
//! to the battlefield.
//! {5}{B}{B}: Put this card from your graveyard on top of your library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChampionOfStraySouls
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{3}{B}{B}"),
            &[CostPart::TAP, CostPart::sacrifice_x_others(creature())],
        ))
        .target(&TargetSpec::exactly_x(
            TargetKind::GraveyardCard,
            Filter::All(&[creature(), yours()]),
        ))
        .effect(&return_to_battlefield(target())),
        Ability::activated(Cost::mana(mana("{5}{B}{B}")))
            .in_graveyard()
            .effect(&put_into_library(this(), LibraryPosition::Top)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHAMPION: &str = Card::ChampionOfStraySouls;
    const ELVES: &str = Card::LlanowarElves;

    pub const SCENARIOS: &[Scenario] = &[
        // X is 1 at most, for the one creature card. The ruling says: "You can't target any of the
        // creatures you sacrifice."
        Scenario::new("Champion of Stray Souls trades one creature for the one in the graveyard")
            .battlefield(
                P0,
                &[
                    CHAMPION,
                    Prop::Vanilla,
                    Prop::Flier,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .graveyard(P0, &[Prop::GreenCreature])
            .actions(&[
                ME.activates(CHAMPION, 0),
                ME.deciding(DecisionKind::X, 2),
                ME.x(1),
                ME.picks(Prop::Vanilla),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                Resolve,
                ME.has(Zone::Battlefield, Prop::GreenCreature, 1),
                ME.has(Zone::Battlefield, Prop::Flier, 1),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
            ]),
        // Mana abilities are activated before costs are paid (CR 601.2g), and a tapped creature
        // can be sacrificed.
        Scenario::new("A creature makes mana and is then sacrificed")
            .interaction(&[ELVES])
            .battlefield(
                P0,
                &[
                    CHAMPION,
                    ELVES,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .graveyard(P0, &[Prop::GreenCreature])
            .actions(&[
                ME.activates(CHAMPION, 0),
                ME.deciding(DecisionKind::X, 2),
                ME.x(1),
                ME.has(Zone::Graveyard, ELVES, 1),
                Resolve,
                ME.has(Zone::Battlefield, Prop::GreenCreature, 1),
            ]),
    ];
}
