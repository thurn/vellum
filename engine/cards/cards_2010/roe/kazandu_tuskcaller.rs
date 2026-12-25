// Generated from the card store by `just card header`: notes go below the end marker.
//! Kazandu Tuskcaller {1}{G}
//! Creature — Human Shaman, 1/1
//!
//! Level up {1}{G} ({1}{G}: Put a level counter on this. Level up only as a sorcery.)
//! LEVEL 2-5
//! 1/1
//! {T}: Create a 3/3 green Elephant creature token.
//! LEVEL 6+
//! 1/1
//! {T}: Create two 3/3 green Elephant creature tokens.
// End of the generated card header.
// Provisional (unread 3f154b60c446, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Kazandu Tuskcaller
static ELEPHANT: CardDef = Token::ElephantToken.card();

pub static CARD: CardDef = Printed::KazanduTuskcaller
    .abilities(&[
        Ability::level_up(Cost::mana(mana("{1}{G}"))),
        Ability::static_ability(&LayerSpec::leveled::<2, 5>(&[
            Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
            Modification::grant(0),
        ])),
        Ability::static_ability(&LayerSpec::leveled_from::<6>(&[
            Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
            Modification::grant(1),
        ])),
    ])
    .grants(&[
        Ability::activated(Cost::TAP).effect(&create_tokens(you(), &ELEPHANT, 1)),
        Ability::activated(Cost::TAP).effect(&create_tokens(you(), &ELEPHANT, 2)),
    ])
    .card()
    .creating(&[&ELEPHANT]);
