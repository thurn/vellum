// Generated from the card store by `just card header`: notes go below the end marker.
//! Elspeth, Sun's Nemesis {2}{W}{W}
//! Legendary Planeswalker — Elspeth, loyalty 5
//!
//! −1: Up to two target creatures you control each get +2/+1 until end of turn.
//! −2: Create two 1/1 white Human Soldier creature tokens.
//! −3: You gain 5 life.
//! Escape—{4}{W}{W}, Exile four other cards from your graveyard. (You may cast this card from your
//! graveyard for its escape cost.)
// End of the generated card header.
// Phase draft db2c47c5efd6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Elspeth, Sun's Nemesis
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef = Printed::ElspethSunsNemesis
    .abilities(&[
        Ability::activated(Cost::loyalty(-1))
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 1)],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::loyalty(-2)).effect(&create_tokens(you(), &HUMAN_SOLDIER, 2)),
        Ability::activated(Cost::loyalty(-3)).effect(&gain_life(you(), 5)),
        Ability::escape(),
    ])
    .casting(&[CastingOption::Escape {
        cost: mana("{4}{W}{W}"),
        parts: &[CostPart::exile_other(4, Zone::Graveyard, Filter::Any)],
    }])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
