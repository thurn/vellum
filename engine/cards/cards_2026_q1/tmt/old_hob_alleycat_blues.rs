// Generated from the card store by `just card header`: notes go below the end marker.
//! Old Hob, Alleycat Blues {4}{R}
//! Legendary Creature — Cat Mutant Rebel, 4/4
//!
//! At the beginning of combat on your turn, create a 2/2 red Mutant creature token. It gains haste
//! until end of turn. Destroy it at the beginning of the next end step.
//! {1}{W}: Target attacking creature token gains indestructible until end of turn.
// End of the generated card header.
// Provisional (unread 735222c07e93, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Old Hob, Alleycat Blues
static MUTANT: CardDef = Token::MutantToken.card();

pub static CARD: CardDef = Printed::OldHobAlleycatBlues
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                create_tokens(you(), &MUTANT, 1),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
                delay_with(2, those()),
            ]),
        ),
        Ability::activated(Cost::mana(mana("{1}{W}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Attacking,
                    Filter::Token,
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&destroy(carried_object())),
    ])
    .card()
    .creating(&[&MUTANT]);
