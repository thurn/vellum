// Generated from the card store by `just card header`: notes go below the end marker.
//! The Eleventh Hour {3}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Search your library for a Doctor card, reveal it, put it into your hand, then shuffle.
//! II — Create a Food token and a 1/1 white Human creature token with "Doctor spells you cast cost
//! {1} less to cast."
//! III — Create a token that's a copy of target creature, except it's a legendary Alien named
//! Prisoner Zero.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: The Eleventh Hour
static HUMAN: CardDef = Token::HumanToken
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::Subtype(Subtype::Doctor),
        SpellCost::Less(1),
    ))])
    .card();

pub static CARD: CardDef = Printed::TheEleventhHour
    .abilities(&[
        Ability::chapter(1).effect(&search(
            you(),
            Filter::Subtype(Subtype::Doctor),
            Found::RevealToHand,
        )),
        Ability::chapter(2).effect(&create_tokens_together(
            you(),
            &[(&crate::tokens::FOOD, 1), (&HUMAN, 1)],
        )),
        Ability::chapter(3)
            .target(&TargetSpec::creature())
            .effect(&create_copy_except(you(), target(), ExceptIx::new(0))),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .excepts(&[CopyException(&[
        CopyChange::WithSupertypes(Supertypes::LEGENDARY),
        CopyChange::CreatureType(Subtype::Alien),
        CopyChange::Name("Prisoner Zero"),
    ])])
    .card()
    .creating(&[&crate::tokens::FOOD, &HUMAN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
