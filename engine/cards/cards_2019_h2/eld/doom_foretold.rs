// Generated from the card store by `just card header`: notes go below the end marker.
//! Doom Foretold {2}{W}{B}
//! Enchantment
//!
//! At the beginning of each player's upkeep, that player sacrifices a nonland, nontoken permanent
//! of their choice. If that player can't, they discard a card, they lose 2 life, you draw a card,
//! you gain 2 life, you create a 2/2 white Knight creature token with vigilance, then you sacrifice
//! this enchantment.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Doom Foretold
static KNIGHT: CardDef = Token::KnightToken.keywords(Keywords::VIGILANCE).card();

const SACRIFICED: Filter = Filter::All(&[
    Filter::Not(&Filter::Types(Types::LAND)),
    Filter::Not(&Filter::Token),
]);

pub static CARD: CardDef = Printed::DoomForetold
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &sequence(&[
                sacrifice_chosen(that_player(), SACRIFICED, 1),
                if_then(
                    Condition::Not(&Condition::Did),
                    &sequence(&[
                        discard(that_player(), 1),
                        lose_life(that_player(), 2),
                        draw(you(), 1),
                        gain_life(you(), 2),
                        create_tokens(you(), &KNIGHT, 1),
                        sacrifice(this()),
                    ]),
                ),
            ]),
        ),
    ])
    .card()
    .creating(&[&KNIGHT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("a player with no nonland permanent pays for it on their upkeep")
                .at(1, P0, TurnStep::End)
                .battlefield(P0, &[Card::DoomForetold])
                .battlefield(P1, &[Card::Plains])
                .hand(P1, &[Card::Island])
                .library(P0, &[Card::Swamp; 3])
                .library(P1, &[Card::Swamp; 3])
                .actions(&[
                    advance_to(2, TurnStep::Upkeep),
                    Resolve,
                    THEM.has_cards(Zone::Hand, 0),
                    THEM.life(18),
                    ME.life(22),
                    ME.has_cards(Zone::Hand, 1),
                    ME.has(Zone::Graveyard, Card::DoomForetold, 1),
                ]),
        ];
}
