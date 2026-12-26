// Generated from the card store by `just card header`: notes go below the end marker.
//! Chaplain of Alms {W}
//! Creature — Human Cleric, 1/1
//!
//! First strike
//! Ward {1} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {1}.)
//! Disturb {3}{W} (You may cast this card from your graveyard transformed for its disturb cost.)
//!
//! Chapel Shieldgeist
//! Creature — Spirit Cleric, 2/1
//!
//! Flying, first strike
//! Each creature you control has ward {1}. (Whenever it becomes the target of a spell or ability an
//! opponent controls, counter it unless that player pays {1}.)
//! If Chapel Shieldgeist would be put into a graveyard from anywhere, exile it instead.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::ChaplainOfAlms,
    PrintedShape::ChaplainOfAlms,
    &[
        Printed::ChaplainOfAlms
            .keywords(Keywords::FIRST_STRIKE)
            .abilities(&[Ability::ward(Cost::mana(mana("{1}")))])
            .casting(&[CastingOption::Disturb(mana("{3}{W}"))]),
        Printed::ChapelShieldgeist
            .keywords(Keywords::FIRST_STRIKE.union(Keywords::FLYING))
            .abilities(&[
                Ability::static_ability(&LayerSpec {
                    affected: permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                    condition: None,
                    modifications: &[Modification::grant(0)],
                }),
                Ability::replacing(&Replacement::put_into(
                    &Filter::Named("Chapel Shieldgeist"),
                    Zone::Graveyard,
                    Zone::Exile,
                )),
            ])
            .casting(&[CastingOption::Disturb(mana("{3}{W}"))])
            .grants(&[Ability::ward(Cost::mana(mana("{1}")))]),
    ],
);
