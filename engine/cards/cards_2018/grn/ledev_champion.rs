// Generated from the card store by `just card header`: notes go below the end marker.
//! Ledev Champion {1}{G}{W}
//! Creature — Elf Knight, 2/2
//!
//! Whenever this creature attacks, you may tap any number of untapped creatures you control. This
//! creature gets +1/+1 until end of turn for each creature tapped this way.
//! {3}{G}{W}: Create a 1/1 white Soldier creature token with lifelink.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ledev Champion
static SOLDIER: CardDef = Token::SoldierToken.keywords(Keywords::LIFELINK).card();

pub static CARD: CardDef = Printed::LedevChampion
    .abilities(&[
        whenever_attacks(&sequence(&[
            sequence(&[
                choose_any_number(
                    you(),
                    cards_in(
                        Zone::Battlefield,
                        &you(),
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Not(&Filter::Tapped),
                        ]),
                    ),
                    Prompt::new(Purpose::Choose),
                ),
                Effect::Tap(those()),
            ]),
            modify(
                this(),
                &[Modification::plus_pt_by(
                    &Amount::ThatMany,
                    &Amount::ThatMany,
                )],
                Duration::EndOfTurn,
            ),
        ])),
        Ability::activated(Cost::mana(mana("{3}{G}{W}"))).effect(&create_tokens(
            you(),
            &SOLDIER,
            1,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card()
    .creating(&[&SOLDIER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
