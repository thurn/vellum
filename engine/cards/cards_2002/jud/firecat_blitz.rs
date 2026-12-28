// Generated from the card store by `just card header`: notes go below the end marker.
//! Firecat Blitz {X}{R}{R}
//! Sorcery
//!
//! Create X 1/1 red Elemental Cat creature tokens with haste. Exile them at the beginning of the
//! next end step.
//! Flashback—{R}{R}, Sacrifice X Mountains. (You may cast this card from your graveyard for its
//! flashback cost. Then exile it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ELEMENTAL_CAT: CardDef = Token::ElementalCatToken.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::FirecatBlitz
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            create_tokens_arriving(you(), &ELEMENTAL_CAT, Amount::X, Arrival::NONE),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .casting(&[CastingOption::Flashback {
        cost: mana("{R}{R}"),
        parts: &[CostPart::sacrifice_x(Filter::Subtype(Subtype::Mountain))],
    }])
    .card()
    .creating(&[&ELEMENTAL_CAT]);
