// Generated from the card store by `just card header`: notes go below the end marker.
//! Scarblade's Malice {B}
//! Instant
//!
//! Target creature you control gains deathtouch and lifelink until end of turn. When that creature
//! dies this turn, create a 2/2 black and green Elf creature token.
// End of the generated card header.
// Provisional (unread efb945151083, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Scarblade's Malice
static ELF: CardDef = Token::ElfToken.card();

pub static CARD: CardDef = Printed::ScarbladesMalice
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::AddKeywords(
                        Keywords::DEATHTOUCH.union(Keywords::LIFELINK),
                    )],
                    Duration::EndOfTurn,
                ),
                delay_with(1, target()),
            ])),
        Ability::triggered(
            &Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::Carried(Filter::Types(Types::CREATURE)),
            )
            .until(Duration::EndOfTurn),
        )
        .effect(&create_tokens(you(), &ELF, 1)),
    ])
    .card()
    .creating(&[&ELF]);
