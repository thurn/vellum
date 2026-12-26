// Generated from the card store by `just card header`: notes go below the end marker.
//! Never {1}{B}{B}
//! Sorcery
//!
//! Destroy target creature or planeswalker.
//!
//! Return {3}{B}
//! Sorcery
//!
//! Aftermath (Cast this spell only from your graveyard. Then exile it.)
//! Exile target card from a graveyard. Create a 2/2 black Zombie creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = card_with_shape(
    Card::NeverReturn,
    PrintedShape::Never,
    &[
        Printed::Never.abilities(&[Ability::spell()
            .target(&TargetSpec::permanent(Filter::AnyOf(&[
                creature(),
                Filter::Types(Types::PLANESWALKER),
            ])))
            .effect(&destroy(target()))]),
        Printed::CardReturn
            .abilities(&[Ability::spell()
                .target(&TargetSpec::graveyard_card(Filter::Any))
                .effect(&sequence(&[
                    exile(target()),
                    create_tokens(you(), &ZOMBIE, 1),
                ]))])
            .casting(&[CastingOption::Aftermath]),
    ],
)
.creating(&[&ZOMBIE]);
