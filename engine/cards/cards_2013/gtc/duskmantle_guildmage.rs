// Generated from the card store by `just card header`: notes go below the end marker.
//! Duskmantle Guildmage {U}{B}
//! Creature — Human Wizard, 2/2
//!
//! {1}{U}{B}: Whenever a card is put into an opponent's graveyard from anywhere this turn, that
//! player loses 1 life.
//! {2}{U}{B}: Target player mills two cards.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DuskmantleGuildmage
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{U}{B}"))).effect(&grant_trigger(2)),
        Ability::activated(Cost::mana(mana("{2}{U}{B}")))
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 2)),
        Ability::triggered(
            &Trigger::put_into_graveyard_from(ZoneSet::ALL, vellum_card::Subject::A(Filter::Any))
                .whose(Players::EachOpponent)
                .until(Duration::EndOfTurn),
        )
        .effect(&lose_life(that_player(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GUILDMAGE: &str = Card::DuskmantleGuildmage;
    const ISLAND: &str = Card::Island;
    const SWAMP: &str = Card::Swamp;

    pub const SCENARIOS: &[Scenario] = &[
        // The ruling: "if you activate the first ability twice (and let those abilities resolve) and
        // then activate the second ability targeting an opponent, that player will lose a total of
        // 4 life."
        Scenario::new("Two resolutions each trigger for each of the two milled cards")
            .battlefield(
                P0,
                &[
                    GUILDMAGE, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, SWAMP, SWAMP, SWAMP, SWAMP,
                    SWAMP,
                ],
            )
            .library(P1, &[ISLAND, ISLAND, ISLAND])
            .actions(&[
                ME.activates(GUILDMAGE, 0),
                Resolve,
                ME.activates(GUILDMAGE, 0),
                Resolve,
                ME.activates(GUILDMAGE, 1),
                ME.targets_player(THEM),
                Resolve,
                THEM.has_cards(Zone::Graveyard, 2),
                Action::order_trigger(P0, GUILDMAGE, 2),
                advance_to(1, TurnStep::BeginningOfCombat),
                THEM.life(16),
                ME.life(20),
            ]),
    ];
}
