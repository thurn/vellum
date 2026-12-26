// Generated from the card store by `just card header`: notes go below the end marker.
//! Serra the Benevolent {2}{W}{W}
//! Legendary Planeswalker — Serra, loyalty 4
//!
//! +2: Creatures you control with flying get +1/+1 until end of turn.
//! −3: Create a 4/4 white Angel creature token with flying and vigilance.
//! −6: You get an emblem with "If you control a creature, damage that would reduce your life total
//! to less than 1 reduces it to 1 instead."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Serra the Benevolent
static ANGEL: CardDef = Token::AngelToken
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .card();

pub static EMBLEM: CardDef = card(
    "Serra the Benevolent Emblem",
    &[
        Face::EMPTY.abilities(&[Ability::replacing(&Replacement::damage_life_floor(1))
            .only_if(&exists(&permanents(creature_you_control())))]),
    ],
);

pub static CARD: CardDef = Printed::SerraTheBenevolent
    .abilities(&[
        Ability::activated(Cost::loyalty(2)).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Keywords(Keywords::FLYING),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::loyalty(-3)).effect(&create_tokens(you(), &ANGEL, 1)),
        Ability::activated(Cost::loyalty(-6)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .card()
    .creating(&[&ANGEL, &EMBLEM]);
