// Generated from the card store by `just card header`: notes go below the end marker.
//! Terastodon {6}{G}{G}
//! Creature — Elephant, 9/9
//!
//! When this creature enters, you may destroy up to three target noncreature permanents. For each
//! permanent put into a graveyard this way, its controller creates a 3/3 green Elephant creature
//! token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ELEPHANT: CardDef = Token::ElephantToken.card();

pub static CARD: CardDef = Printed::Terastodon
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to(
            3,
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::CREATURE)),
        ))
        .effect(&sequence(&[
            may(you(), &destroy(target())),
            for_each_object(
                matching(&those(), Filter::InZone(Zone::Graveyard)),
                &create_tokens(controller_of(Objects::Each), &ELEPHANT, 1),
            ),
        ]))])
    .card()
    .creating(&[&ELEPHANT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TREASURE: &str = "Treasure Token";

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "a destroyed token earns an Elephant, and an indestructible permanent earns nothing",
    )
    .interaction(&[Card::StrikeItRich, Card::DarksteelCitadel])
    .battlefield(P0, &[Card::Forest; 8])
    .hand(P0, &[Card::Terastodon])
    .hand(P1, &[Card::StrikeItRich])
    .permanents(P1, &[Permanent::token(TREASURE)])
    .battlefield(P1, &[Card::DarksteelCitadel])
    .actions(&[
        ME.casts(Card::Terastodon),
        Resolve,
        ME.target_count(2),
        ME.targets(TREASURE),
        ME.targets(Card::DarksteelCitadel),
        Resolve,
        ME.yes(),
        THEM.controls(TREASURE, 0),
        THEM.controls(Card::DarksteelCitadel, 1),
        THEM.controls(Token::ElephantToken.name, 1),
    ])];
}
