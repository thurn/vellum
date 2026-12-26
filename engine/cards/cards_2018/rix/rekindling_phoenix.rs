// Generated from the card store by `just card header`: notes go below the end marker.
//! Rekindling Phoenix {2}{R}{R}
//! Creature — Phoenix, 4/3
//!
//! Flying
//! When this creature dies, create a 0/1 red Elemental creature token with "At the beginning of
//! your upkeep, sacrifice this token and return target card named Rekindling Phoenix from your
//! graveyard to the battlefield. It gains haste until end of turn."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Rekindling Phoenix
static ELEMENTAL: CardDef = Token::ElementalTokenR01
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Named("Rekindling Phoenix"),
                    Filter::Owned(&Players::You),
                ]),
            ))
            .effect(&sequence(&[
                sacrifice(this()),
                return_to_battlefield(target()),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card();

pub static CARD: CardDef = Printed::RekindlingPhoenix
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &ELEMENTAL, 1))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And, Join::Stop])
        .refers(&[(1, Reference::Name), (2, Reference::It)])])
    .card()
    .creating(&[&ELEMENTAL]);
