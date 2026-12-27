// Generated from the card store by `just card header`: notes go below the end marker.
//! Pallid Mycoderm {3}{W}
//! Creature — Fungus, 2/4
//!
//! At the beginning of your upkeep, put a spore counter on this creature.
//! Remove three spore counters from this creature: Create a 1/1 green Saproling creature token.
//! Sacrifice a Saproling: Each creature you control that's a Fungus or a Saproling gets +1/+1 until
//! end of turn.
// End of the generated card header.
// Provisional (unread 76eff0258d00, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Pallid Mycoderm
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef =
    Printed::PallidMycoderm
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(this(), CounterKind::Spore, 1)),
            Ability::activated(Cost::of_parts(&[CostPart::remove_n(CounterKind::Spore, 3)]))
                .effect(&create_tokens(you(), &SAPROLING, 1)),
            Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
                Subtype::Saproling,
            ))]))
            .effect(&modify(
                permanents(Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Fungus),
                        Filter::Subtype(Subtype::Saproling),
                    ]),
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
        ])
        .card()
        .creating(&[&SAPROLING]);
