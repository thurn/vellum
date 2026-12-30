// Generated from the card store by `just card header`: notes go below the end marker.
//! Otharri, Suns' Glory {3}{R}{W}
//! Legendary Creature — Phoenix, 3/3
//!
//! Flying, lifelink, haste
//! Whenever Otharri attacks, you get an experience counter. Then create a 2/2 red Rebel creature
//! token that's tapped and attacking for each experience counter you have.
//! {2}{R}{W}, Tap an untapped Rebel you control: Return this card from your graveyard to the
//! battlefield tapped.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Otharri, Suns' Glory
use vellum_card::PutOnto;
use vellum_card::cost::{Chosen, Measure};
static REBEL: CardDef = Token::RebelToken.card();

pub static CARD: CardDef = Printed::OtharriSunsGlory
    .keywords(
        Keywords::FLYING
            .union(Keywords::HASTE)
            .union(Keywords::LIFELINK),
    )
    .abilities(&[
        whenever_attacks(&sequence(&[
            add_player_counters(you(), CounterKind::Experience, 1),
            create_tokens_arriving(
                you(),
                &REBEL,
                Amount::PlayerCounters(Players::You, CounterKind::Experience),
                Arrival::attacking(each_opponent()),
            ),
        ])),
        Ability::activated(Cost::of(
            mana("{2}{R}{W}"),
            &[CostPart::Chosen(
                CostAction::Tap,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Rebel),
                        Filter::Whose(&Players::You),
                    ]),
                    other: false,
                    measure: Measure::Count(1),
                },
            )],
        ))
        .in_graveyard()
        .effect(&put_onto_battlefield(&PutOnto {
            objects: this(),
            under: None,
            tapped: true,
            linked: false,
            attacking: None,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        })),
    ])
    .wordings(&[Wording::of(0).says_you_at(&[0]).joined(&[Join::StopThen])])
    .card()
    .creating(&[&REBEL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OTHARRI: &str = Card::OtharriSunsGlory;
    const REBEL: &str = "Rebel Token";

    pub const SCENARIOS: &[Scenario] = &[
        // The counter is gained first, so the first attack already makes one Rebel.
        Scenario::new("The first attack makes one Rebel that is tapped and attacking")
            .battlefield(P0, &[OTHARRI])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(OTHARRI),
                Resolve,
                ME.player_counters(CounterKind::Experience, 1),
                ME.controls(REBEL, 1),
                ME.tapped(REBEL, 1),
                ME.attacking(REBEL, 1),
            ]),
    ];
}
