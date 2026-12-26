// Generated from the card store by `just card header`: notes go below the end marker.
//! Underrealm Lich {3}{B}{G}
//! Creature — Zombie Elf Shaman, 4/3
//!
//! If you would draw a card, instead look at the top three cards of your library, then put one into
//! your hand and the rest into your graveyard.
//! Pay 4 life: This creature gains indestructible until end of turn. Tap it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TAKE_ONE: Choose = Choose {
    count: 1,
    up_to: false,
    filter: Filter::Any,
    to: PutTo::Hand { reveal: false },
    different: None,
};

pub static CARD: CardDef = Printed::UnderrealmLich
    .abilities(&[
        Ability::replacing(&Replacement::draws(Players::You)).effect(&dig_choose(
            you(),
            3,
            &TAKE_ONE,
            LibraryRest::Graveyard,
        )),
        Ability::activated(Cost::of_parts(&[CostPart::Life(4)])).effect(&sequence(&[
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
            Effect::Tap(this()),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
