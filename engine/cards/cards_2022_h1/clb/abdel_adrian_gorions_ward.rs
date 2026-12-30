// Generated from the card store by `just card header`: notes go below the end marker.
//! Abdel Adrian, Gorion's Ward {4}{W}
//! Legendary Creature — Human Warrior, 4/4
//!
//! When Abdel Adrian enters, exile any number of other nonland permanents you control until Abdel
//! Adrian leaves the battlefield. Create a 1/1 white Soldier creature token for each permanent
//! exiled this way.
//! Choose a Background (You can have a Background as a second commander.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Abdel Adrian, Gorion's Ward
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::AbdelAdrianGorionsWard
    .abilities(&[
        when_enters(&sequence(&[
            sequence(&[
                choose_any_number(
                    you(),
                    Objects::Other(&permanents(Filter::All(&[
                        Filter::Not(&Filter::Types(Types::LAND)),
                        Filter::Whose(&Players::You),
                    ]))),
                    Prompt::new(Purpose::Choose).places(Place::Exile, Place::None),
                ),
                exile_until_this_leaves(those()),
            ]),
            create_tokens_arriving(you(), &SOLDIER, Amount::ThatMany, Arrival::NONE),
        ])),
        Ability::commander_keyword(CommanderKeyword::ChooseABackground),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card()
    .creating(&[&SOLDIER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ABDEL: &str = Card::AbdelAdrianGorionsWard;
    const PLAINS: &str = Card::Plains;
    const BEARS: &str = Card::GrizzlyBears;
    const OGRE: &str = Card::GrayOgre;
    const SWORDS: &str = Card::SwordsToPlowshares;
    const SOLDIER: &str = "Soldier Token";

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Abdel Adrian makes a Soldier for each permanent exiled, and they all return together",
    )
    .interaction(&[SWORDS])
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(
        P0,
        &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, BEARS, OGRE],
    )
    .hand(P0, &[ABDEL, SWORDS])
    .actions(&[
        ME.casts(ABDEL),
        Resolve,
        Resolve,
        ME.picks_up_to(BEARS),
        ME.picks_up_to(OGRE),
        ME.has(Zone::Exile, BEARS, 1),
        ME.has(Zone::Exile, OGRE, 1),
        ME.controls(SOLDIER, 2),
        ME.casts(SWORDS),
        ME.targets(ABDEL),
        Resolve,
        ME.controls(BEARS, 1),
        ME.controls(OGRE, 1),
        ME.controls(SOLDIER, 2),
    ])];
}
