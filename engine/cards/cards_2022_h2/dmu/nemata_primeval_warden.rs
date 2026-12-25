// Generated from the card store by `just card header`: notes go below the end marker.
//! Nemata, Primeval Warden {2}{B}{G}
//! Legendary Creature — Treefolk, 3/4
//!
//! Reach
//! If a creature an opponent controls would die, exile it instead. When you do, create a 1/1 green
//! Saproling creature token.
//! {G}, Sacrifice a Saproling: Nemata gets +2/+2 until end of turn.
//! {1}{B}, Sacrifice two Saprolings: Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Nemata, Primeval Warden
static SAPROLING: CardDef = Token::SaprolingToken.card();

const OPPONENTS_CREATURE: Filter =
    Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]);

pub static CARD: CardDef = Printed::NemataPrimevalWarden
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::replacing(&Replacement::exiles_dying(&OPPONENTS_CREATURE))
            .effect(&reflexive_always(1)),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&create_tokens(you(), &SAPROLING, 1)),
        Ability::activated(Cost::of(
            mana("{G}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Saproling))],
        ))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(
            mana("{1}{B}"),
            &[CostPart::sacrifice_n(
                Filter::Subtype(Subtype::Saproling),
                2,
            )],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card()
    .creating(&[&SAPROLING]);
