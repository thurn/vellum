// Generated from the card store by `just card header`: notes go below the end marker.
//! Pharika, God of Affliction {1}{B}{G}
//! Legendary Enchantment Creature — God, 5/5
//!
//! Indestructible
//! As long as your devotion to black and green is less than seven, Pharika isn't a creature.
//! {B}{G}: Exile target creature card from a graveyard. Its owner creates a 1/1 black and green
//! Snake enchantment creature token with deathtouch.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SNAKE: CardDef = Token::SnakeToken.keywords(Keywords::DEATHTOUCH).card();

pub static CARD: CardDef = Printed::PharikaGodOfAffliction
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        not_creature_below_devotion(Colors::BLACK.union(Colors::GREEN), 7),
        Ability::activated(Cost::mana(mana("{B}{G}")))
            .target(&TargetSpec::graveyard_card(creature()))
            .effect(&sequence(&[
                exile(target()),
                create_tokens(Players::OwnerOf(target()), &SNAKE, 1),
            ])),
    ])
    .card()
    .creating(&[&SNAKE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("The owner of a card exiled from an opponent's graveyard gets the Snake")
                .battlefield(
                    P0,
                    &[Card::PharikaGodOfAffliction, Card::Swamp, Card::Forest],
                )
                .graveyard(P1, &[Prop::Vanilla])
                .actions(&[
                    ME.activates(Card::PharikaGodOfAffliction, 1),
                    Resolve,
                    ME.creature(Card::PharikaGodOfAffliction, false),
                    THEM.has(Zone::Exile, Prop::Vanilla, 1),
                    ME.controls("Snake Token", 0),
                    THEM.controls("Snake Token", 1),
                ]),
        ];
}
