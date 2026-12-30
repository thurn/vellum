// Generated from the card store by `just card header`: notes go below the end marker.
//! Mogg Infestation {3}{R}{R}
//! Sorcery
//!
//! Destroy all creatures target player controls. For each creature that died this way, that player
//! creates two 1/1 red Goblin creature tokens.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::MoggInfestation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            destroy(permanents_controlled_by(&target_player(), creature())),
            create_tokens_arriving(
                target_player(),
                &GOBLIN,
                Amount::Times(
                    2,
                    &Amount::Count(&matching(&those(), Filter::InZone(Zone::Graveyard))),
                ),
                Arrival::NONE,
            ),
        ]))])
    .card()
    .creating(&[&GOBLIN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::MoggInfestation;
    const GOBLIN_TOKEN: &str = "Goblin Token";

    pub const SCENARIOS: &[Scenario] = &[
        // A token that dies counts as a creature that died.
        Scenario::new("A token and a card that die each become two Goblins")
            .battlefield(P0, &[Card::Mountain; 5])
            .hand(P0, &[SPELL])
            .battlefield(P1, &[Prop::Vanilla])
            .permanents(P1, &[Permanent::token(GOBLIN_TOKEN)])
            .actions(&[
                ME.casts(SPELL),
                ME.targets_player(THEM),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Vanilla, 1),
                THEM.controls(GOBLIN_TOKEN, 4),
            ]),
    ];
}
