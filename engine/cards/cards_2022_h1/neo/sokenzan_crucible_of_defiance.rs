// Generated from the card store by `just card header`: notes go below the end marker.
//! Sokenzan, Crucible of Defiance
//! Legendary Land
//!
//! {T}: Add {R}.
//! Channel — {3}{R}, Discard this card: Create two 1/1 colorless Spirit creature tokens. They gain
//! haste until end of turn. This ability costs {1} less to activate for each legendary creature you
//! control.
// End of the generated card header.
// Provisional (unread 12fba3118e2e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sokenzan, Crucible of Defiance
static SPIRIT: CardDef = Token::SpiritTokenC11.card();

pub static CARD: CardDef = Printed::SokenzanCrucibleOfDefiance
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        Ability::channel(mana("{3}{R}"))
            .costs_less_by(&Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ]))))
            .effect(&sequence(&[
                create_tokens(you(), &SPIRIT, 2),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&SPIRIT]);
