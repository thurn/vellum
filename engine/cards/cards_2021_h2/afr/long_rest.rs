// Generated from the card store by `just card header`: notes go below the end marker.
//! Long Rest {X}{G}{G}{G}
//! Sorcery
//!
//! Return X target cards with different mana values from your graveyard to your hand. If eight or
//! more cards were returned to your hand this way, your life total becomes equal to your starting
//! life total. Exile Long Rest.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
/// "X target cards with different mana values from your graveyard".
static RESTED: TargetSpec =
    TargetSpec::exactly_x(TargetKind::GraveyardCard, Filter::Owned(&Players::You))
        .different(Quality::ManaValue);

pub static CARD: CardDef = Printed::LongRest
    .abilities(&[Ability::spell().target(&RESTED).effect(&sequence(&[
        return_to_hand(target()),
        if_then(
            Condition::Compare(
                Amount::Count(&Objects::Those),
                Comparison::AtLeast,
                Amount::Fixed(8),
            ),
            &set_life(you(), Amount::StartingLife(Players::You)),
        ),
        exile(this()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REST: &str = Card::LongRest;

    pub const SCENARIOS: &[Scenario] = &[
        // Once Shock is a target, Lava Spike, which has the same mana value, can't be one, so
        // Island is the only other target and is chosen without asking.
        Scenario::new("Long Rest targets cards with different mana values")
            .interaction(&[Card::LavaSpike, Card::Shock])
            .life(P0, 5)
            .battlefield(P0, &[Card::Forest; 5])
            .graveyard(P0, &[Card::Island, Card::Shock, Card::LavaSpike])
            .hand(P0, &[REST])
            .actions(&[
                ME.casts(REST),
                ME.x(2),
                ME.targets(Card::Shock),
                Resolve,
                ME.has(Zone::Hand, Card::Shock, 1),
                ME.has(Zone::Hand, Card::Island, 1),
                ME.has(Zone::Graveyard, Card::LavaSpike, 1),
                ME.has(Zone::Exile, REST, 1),
                ME.life(5),
            ]),
        Scenario::new("Long Rest resets the life total when it returns eight cards")
            .interaction(&[Card::Murder, Card::Shock])
            .life(P0, 5)
            .battlefield(P0, &[Card::Forest; 11])
            .graveyard(
                P0,
                &[
                    Card::Island,
                    Card::Shock,
                    Card::GrizzlyBears,
                    Card::Murder,
                    Card::HillGiant,
                    Card::AirElemental,
                    Card::CrawWurm,
                    Card::WhiptailWurm,
                ],
            )
            .hand(P0, &[REST])
            .actions(&[
                ME.casts(REST),
                ME.x(8),
                ME.targets(Card::Island),
                ME.targets(Card::Shock),
                ME.targets(Card::GrizzlyBears),
                ME.targets(Card::Murder),
                ME.targets(Card::HillGiant),
                ME.targets(Card::AirElemental),
                ME.targets(Card::CrawWurm),
                Resolve,
                ME.has_cards(Zone::Hand, 8),
                ME.life(20),
            ]),
    ];
}
