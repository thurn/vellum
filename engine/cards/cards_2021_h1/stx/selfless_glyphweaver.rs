// Generated from the card store by `just card header`: notes go below the end marker.
//! Selfless Glyphweaver {2}{W}
//! Creature — Human Cleric, 2/3
//!
//! Exile this creature: Creatures you control gain indestructible until end of turn.
//!
//! Deadly Vanity {5}{B}{B}{B}
//! Sorcery
//!
//! Choose a creature or planeswalker, then destroy all other creatures and planeswalkers.
// End of the generated card header.

use crate::prelude::*;

/// "Creature or planeswalker", every player's.
const CREATURE_OR_PLANESWALKER: Filter = Filter::Types(Types::CREATURE.union(Types::PLANESWALKER));

pub static CARD: CardDef = card_with_shape(
    Card::SelflessGlyphweaverDeadlyVanity,
    PrintedShape::SelflessGlyphweaver,
    &[
        Printed::SelflessGlyphweaver.abilities(&[Ability::activated(Cost::of_parts(&[
            CostPart::EXILE,
        ]))
        .effect(&modify(
            permanents(creature_you_control()),
            &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
            Duration::EndOfTurn,
        ))]),
        Printed::DeadlyVanity.abilities(&[Ability::spell().effect(&sequence(&[
            choose(
                you(),
                permanents(CREATURE_OR_PLANESWALKER),
                Prompt::new(Purpose::Choose).most(1),
            ),
            destroy(except_those(&permanents(CREATURE_OR_PLANESWALKER))),
        ]))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WEAVER: &str = Card::SelflessGlyphweaverDeadlyVanity;
    const BEAR: &str = Card::GrizzlyBears;
    const DJINN: &str = Card::MahamotiDjinn;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Deadly Vanity destroys every creature but the one chosen")
            .interaction(&[WEAVER])
            .hand(P0, &[WEAVER])
            .battlefield(
                P0,
                &[
                    BEAR,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .battlefield(P1, &[DJINN])
            .actions(&[
                ME.casts_face(WEAVER, FaceIx::BACK),
                Resolve,
                ME.chooses(DecisionKind::ChooseObject, DJINN),
                THEM.has(Zone::Battlefield, DJINN, 1),
                ME.has(Zone::Graveyard, BEAR, 1),
            ]),
        Scenario::new("Selfless Glyphweaver exiles itself to make your creatures indestructible")
            .interaction(&[WEAVER])
            .hand(P0, &[Card::DoomBlade])
            .battlefield(P0, &[WEAVER, BEAR, Card::Swamp, Card::Swamp])
            .actions(&[
                ME.activates(WEAVER, 0),
                Resolve,
                ME.casts(Card::DoomBlade),
                ME.targets(BEAR),
                Resolve,
                ME.has(Zone::Exile, WEAVER, 1),
                ME.has(Zone::Battlefield, BEAR, 1),
            ]),
    ];
}
