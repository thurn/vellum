// Generated from the card store by `just card header`: notes go below the end marker.
//! Undead Alchemist {3}{U}
//! Creature — Zombie, 4/2
//!
//! If a Zombie you control would deal combat damage to a player, instead that player mills that
//! many cards.
//! Whenever a creature card is put into an opponent's graveyard from their library, exile that card
//! and create a 2/2 black Zombie creature token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::UndeadAlchemist
    .abilities(&[
        Ability::replacing(&Replacement::damage_to_player_mills(&DamageMatch {
            source: Filter::All(&[Filter::Subtype(Subtype::Zombie), yours()]),
            to: Some(Recipients::Players(Players::EachPlayer)),
            combat: Some(true),
        })),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::PutIntoGraveyard {
                        from: Some(Zone::Library),
                    },
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
                .whose(Players::EachOpponent)
            },
        )
        .effect(&sequence(&[
            exile(that_card()),
            create_tokens(you(), &ZOMBIE, 1),
        ])),
    ])
    .card()
    .creating(&[&ZOMBIE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ALCHEMIST: &str = Card::UndeadAlchemist;
    const CORPSE: &str = Card::WalkingCorpse;
    const BALOTH: &str = Card::FrenziedBaloth;
    const ZOMBIE: &str = "Zombie Token";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Undead Alchemist mills for its combat damage and takes the creature cards")
            .battlefield(P0, &[ALCHEMIST])
            .library(P1, &[CORPSE; 6])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ALCHEMIST),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(20),
                THEM.has_cards(Zone::Library, 2),
                THEM.has(Zone::Exile, CORPSE, 4),
                ME.controls(ZOMBIE, 4),
            ]),
        // Only one of them replaces the damage, and each makes a Zombie for the card.
        Scenario::new("Two Undead Alchemists mill once and make a Zombie each for one card")
            .battlefield(P0, &[ALCHEMIST, ALCHEMIST])
            .library(
                P1,
                &[
                    CORPSE,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ALCHEMIST),
                ME.done_attacking(),
                ME.chooses(DecisionKind::TriggerOrder, ALCHEMIST),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(20),
                THEM.has_cards(Zone::Library, 2),
                THEM.has(Zone::Exile, CORPSE, 1),
                ME.controls(ZOMBIE, 2),
            ]),
        // It prevents nothing, so "combat damage can't be prevented" does not stop it.
        Scenario::new("Undead Alchemist replaces combat damage that can't be prevented")
            .interaction(&[BALOTH])
            .battlefield(P0, &[ALCHEMIST, BALOTH])
            .library(P1, &[Card::Island; 6])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(ALCHEMIST),
                ME.attacks_with(BALOTH),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(17),
                THEM.has_cards(Zone::Library, 2),
            ]),
    ];
}
