// Generated from the card store by `just card header`: notes go below the end marker.
//! Glimmer Seeker {2}{W}
//! Creature — Human Survivor, 3/3
//!
//! Survival — At the beginning of your second main phase, if this creature is tapped, draw a card
//! if you control a Glimmer creature. If you don't control a Glimmer creature, create a 1/1 white
//! Glimmer enchantment creature token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Glimmer Seeker
static GLIMMER: CardDef = Token::GlimmerToken.card();

const GLIMMERS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Subtype(Subtype::Glimmer),
    Filter::Whose(&Players::You),
    Filter::InZone(Zone::Battlefield),
]));

pub static CARD: CardDef = Printed::GlimmerSeeker
    .abilities(&[
        Ability::triggered(&Trigger::first_step(TurnStep::PostcombatMain, Players::You))
            .only_if(&Condition::Is(this(), Filter::Tapped))
            .effect(&if_else(
                Condition::Compare(
                    Amount::Count(&GLIMMERS),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                &draw(you(), 1),
                &create_tokens(you(), &GLIMMER, 1),
            )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Survival")])
    .card()
    .creating(&[&GLIMMER]);
