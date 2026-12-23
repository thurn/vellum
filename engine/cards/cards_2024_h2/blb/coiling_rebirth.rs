// Generated from the card store by `just card header`: notes go below the end marker.
//! Coiling Rebirth {3}{B}{B}
//! Sorcery
//!
//! Gift a card (You may promise an opponent a gift as you cast this spell. If you do, they draw a
//! card before its other effects.)
//! Return target creature card from your graveyard to the battlefield. Then if the gift was
//! promised and that creature isn't legendary, create a token that's a copy of that creature,
//! except it's 1/1.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::GIFT_A_CARD;

pub static CARD: CardDef = Printed::CoilingRebirth
    .excepts(&[CopyException::ONE_ONE])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            creature(),
            yours(),
        ])))
        .effect(&sequence(&[
            Effect::gift_promised(&GIFT_A_CARD),
            return_to_battlefield(target()),
            if_then(
                Condition::All(&[
                    Condition::Paid(CastingKind::Gift),
                    Condition::Is(
                        Objects::Those,
                        Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
                    ),
                ]),
                &create_copy_except(you(), those(), ExceptIx::new(0)),
            ),
        ]))])
    .casting(&[CastingOption::Gift])
    .card();
