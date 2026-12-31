// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Airbrusher {1}{R}
//! Creature — Goblin Employee, 2/1
//!
//! Whenever you place a sticker, create a Treasure token. If it's an art sticker, instead create
//! two Treasure tokens. (They're artifacts with "{T}, Sacrifice this token: Add one mana of any
//! color.")
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TREASURE: CardDef = Token::TreasureToken.card();

pub static CARD: CardDef = Printed::GoblinAirbrusher
    .abilities(&[Ability::triggered(&Trigger::puts_sticker(
        Players::You,
        None,
        vellum_card::Subject::A(Filter::Any),
    ))
    .effect(&if_else(
        Condition::PlacedSticker(StickerKind::Art),
        &create_tokens(you(), &TREASURE, 2),
        &create_tokens(you(), &TREASURE, 1),
    ))])
    .card()
    .creating(&[&TREASURE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// "Eldrazi Guacamole Tightrope": slot 3 is its first art sticker and slot 9 its second power
    /// and toughness, which costs three tickets.
    const SHEETS: &[vellum_card::SheetId] = &[vellum_card::SheetId::new(1)];
    const BEARS: &str = Card::GrizzlyBears;
    const DANCER: &str = Card::ProficientPyrodancer;
    const ROBOT: &str = Card::Ticketomaton;
    const AIRBRUSHER: &str = Card::GoblinAirbrusher;
    const TREASURES: &str = Token::TreasureToken.name;
    const LANDS: &[&str] = &[
        AIRBRUSHER,
        BEARS,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
    ];
    const THEIR_LANDS: &[&str] = &[
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("an art sticker gives two Treasures and each later sticker gives its own")
            .interaction(&[DANCER, ROBOT])
            .hand(P0, &[DANCER, ROBOT])
            .battlefield(P0, LANDS)
            .player_counters(
                P0,
                &[Counters {
                    kind: CounterKind::Ticket,
                    count: 2,
                }],
            )
            .sticker_sheets(P0, SHEETS)
            .actions(&[
                ME.casts(DANCER),
                Resolve,
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, 3),
                Resolve,
                ME.controls(TREASURES, 2),
                ME.casts(ROBOT),
                Resolve,
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, 9),
                Resolve,
                ME.controls(TREASURES, 3),
            ]),
        Scenario::new("a sticker that follows its creature to the graveyard is not placed again")
            .interaction(&[DANCER, Card::LightningBolt])
            .hand(P0, &[DANCER, Card::LightningBolt])
            .battlefield(P0, LANDS)
            .sticker_sheets(P0, SHEETS)
            .actions(&[
                ME.casts(DANCER),
                Resolve,
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, 3),
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets(BEARS),
                Resolve,
                ME.has(Zone::Graveyard, BEARS, 1),
                stack(0),
                ME.controls(TREASURES, 2),
            ]),
        Scenario::new("whoever controls Goblin Airbrusher is paid only for their own stickers")
            .at(1, P1, TurnStep::PrecombatMain)
            .hand(P1, &[Card::ActOfTreason, DANCER])
            .battlefield(P1, THEIR_LANDS)
            .battlefield(P0, &[AIRBRUSHER])
            .sticker_sheets(P1, SHEETS)
            .interaction(&[Card::ActOfTreason, DANCER])
            .actions(&[
                THEM.casts(Card::ActOfTreason),
                Resolve,
                THEM.casts(DANCER),
                Resolve,
                Resolve,
                THEM.puts_sticker(0, 3),
                Resolve,
                THEM.controls(TREASURES, 2),
                ME.controls(TREASURES, 0),
            ]),
        Scenario::new("another player's sticker gives Goblin Airbrusher's controller nothing")
            .at(1, P1, TurnStep::PrecombatMain)
            .interaction(&[DANCER])
            .hand(P1, &[DANCER])
            .battlefield(P1, THEIR_LANDS)
            .battlefield(P0, &[AIRBRUSHER])
            .sticker_sheets(P1, SHEETS)
            .actions(&[
                THEM.casts(DANCER),
                Resolve,
                Resolve,
                THEM.puts_sticker(0, 3),
                stack(0),
                ME.controls(TREASURES, 0),
                THEM.controls(TREASURES, 0),
            ]),
        Scenario::new("taking Goblin Airbrusher with its trigger on the stack takes no Treasures")
            .hand(P0, &[DANCER])
            .hand(P1, &[Card::RayOfCommand])
            .battlefield(P0, LANDS)
            .battlefield(
                P1,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .sticker_sheets(P0, SHEETS)
            .interaction(&[Card::RayOfCommand, DANCER])
            .actions(&[
                ME.casts(DANCER),
                Resolve,
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, 3),
                ME.passes(),
                THEM.casts(Card::RayOfCommand),
                THEM.targets(AIRBRUSHER),
                Resolve,
                Resolve,
                ME.controls(TREASURES, 2),
                THEM.controls(TREASURES, 0),
            ]),
    ];
}
