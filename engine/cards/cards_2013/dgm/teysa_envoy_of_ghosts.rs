// Generated from the card store by `just card header`: notes go below the end marker.
//! Teysa, Envoy of Ghosts {5}{W}{B}
//! Legendary Creature — Human Advisor, 4/4
//!
//! Vigilance, protection from creatures
//! Whenever a creature deals combat damage to you, destroy that creature. Create a 1/1 white and
//! black Spirit creature token with flying.
// End of the generated card header.
// Provisional (unread 2b200c1c8472, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Teysa, Envoy of Ghosts
use vellum_card::Subject;
static SPIRIT: CardDef = Token::SpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::TeysaEnvoyOfGhosts
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::From(
                &Filter::Types(Types::CREATURE),
            ))],
        }),
        Ability::triggered(&Trigger::deals_damage_to(
            Subject::A(Filter::Types(Types::CREATURE)),
            Players::You,
            true,
        ))
        .effect(&sequence(&[
            destroy(that_card()),
            create_tokens(you(), &SPIRIT, 1),
        ])),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::Stop])
        .refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card()
    .creating(&[&SPIRIT]);
