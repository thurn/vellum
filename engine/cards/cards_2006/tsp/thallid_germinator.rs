// Generated from the card store by `just card header`: notes go below the end marker.
//! Thallid Germinator {2}{G}
//! Creature — Fungus, 2/2
//!
//! At the beginning of your upkeep, put a spore counter on this creature.
//! Remove three spore counters from this creature: Create a 1/1 green Saproling creature token.
//! Sacrifice a Saproling: Target creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 12ab60a34f36, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Thallid Germinator
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef =
    Printed::ThallidGerminator
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&add_counters(this(), CounterKind::Spore, 1)),
            Ability::activated(Cost::of_parts(&[CostPart::remove_n(CounterKind::Spore, 3)]))
                .effect(&create_tokens(you(), &SAPROLING, 1)),
            Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(
                Subtype::Saproling,
            ))]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
        ])
        .card()
        .creating(&[&SAPROLING]);
