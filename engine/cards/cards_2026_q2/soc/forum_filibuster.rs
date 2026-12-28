// Generated from the card store by `just card header`: notes go below the end marker.
//! Forum Filibuster {3}{W}{W}
//! Enchantment
//!
//! At the beginning of your upkeep, create a 2/1 white and black Inkling creature token with
//! flying. When you do, return up to one target Aura or Equipment card from your graveyard to the
//! battlefield attached to that token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static INKLING: CardDef = Token::InklingToken.keywords(Keywords::FLYING).card();

const UPKEEP: Trigger = Trigger::step(TurnStep::Upkeep, Players::You);
const AURA_OR_EQUIPMENT: Filter = Filter::All(&[
    Filter::AnyOf(&[
        Filter::Subtype(Subtype::Aura),
        Filter::Subtype(Subtype::Equipment),
    ]),
    Filter::Owned(&Players::You),
]);
const RETURNED: PutOnto = onto_battlefield(target());

pub static CARD: CardDef = Printed::ForumFilibuster
    .abilities(&[
        Ability::triggered(&UPKEEP).effect(&sequence(&[
            create_tokens(you(), &INKLING, 1),
            reflexive_carrying_objects(Condition::Did, 1, &Objects::Those),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                AURA_OR_EQUIPMENT,
            ))
            .effect(&put_onto_attached(
                &RETURNED,
                &Filter::OneOf(&Objects::Carried),
            )),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Token))])])
    .card()
    .creating(&[&INKLING]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
