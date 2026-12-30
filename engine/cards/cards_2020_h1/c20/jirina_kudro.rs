// Generated from the card store by `just card header`: notes go below the end marker.
//! Jirina Kudro {1}{R}{W}{B}
//! Legendary Creature — Human Soldier, 3/3
//!
//! When Jirina Kudro enters, create a 1/1 white Human Soldier creature token for each time you've
//! cast a commander from the command zone this game.
//! Other Humans you control get +2/+0.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef = Printed::JirinaKudro
    .abilities(&[
        when_enters(&create_tokens_arriving(
            you(),
            &HUMAN_SOLDIER,
            Amount::CommanderCasts(Players::You),
            Arrival::NONE,
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Human),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
    ])
    .card()
    .creating(&[&HUMAN_SOLDIER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const JIRINA: &str = Card::JirinaKudro;
    const LANDS: [&str; 6] = [
        Card::Mountain,
        Card::Swamp,
        Card::Plains,
        Card::Plains,
        Card::Plains,
        Card::Plains,
    ];
    const SOLDIER: &str = Token::HumanSoldierToken.name;

    pub const SCENARIOS: &[Scenario] = &[
        // The one cast from the command zone is the one that brought her.
        Scenario::new("Jirina counts the commander cast that brought her")
            .format(GameFormat::Commander)
            .command_zone(P0, &[JIRINA])
            .command_zone(P1, &[Prop::GreenCreature])
            .battlefield(P0, &LANDS)
            .actions(&[
                ME.casts(JIRINA),
                Resolve,
                Resolve,
                ME.controls(SOLDIER, 1),
                ME.token_pt(SOLDIER, 3, 1),
            ]),
        Scenario::new("Jirina cast from a hand with no commander cast makes nothing")
            .hand(P0, &[JIRINA])
            .battlefield(P0, &LANDS)
            .actions(&[ME.casts(JIRINA), Resolve, Resolve, ME.controls(SOLDIER, 0)]),
    ];
}
