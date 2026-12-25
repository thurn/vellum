// Generated from the card store by `just card header`: notes go below the end marker.
//! Tezzeret the Schemer {2}{U}{B}
//! Legendary Planeswalker — Tezzeret, loyalty 5
//!
//! +1: Create a colorless artifact token named Etherium Cell with "{T}, Sacrifice this token: Add
//! one mana of any color."
//! −2: Target creature gets +X/-X until end of turn, where X is the number of artifacts you
//! control.
//! −7: You get an emblem with "At the beginning of combat on your turn, target artifact you control
//! becomes an artifact creature with base power and toughness 5/5."
// End of the generated card header.
// Provisional (unread dcecd46a2184, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Tezzeret the Schemer
static ETHERIUM_CELL: CardDef = Token::EtheriumCell
    .abilities(&[Ability::mana(tap_and_sacrifice(), ManaSet::any_color(1))])
    .card();
pub static EMBLEM: CardDef = card(
    "Tezzeret the Schemer Emblem",
    &[Face::EMPTY.abilities(&[Ability::triggered(&Trigger::step(
        TurnStep::BeginningOfCombat,
        Players::You,
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
    ))
    .effect(&modify(
        target(),
        &[
            Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
            Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
        ],
        Duration::Indefinite,
    ))])],
);

pub static CARD: CardDef = Printed::TezzeretTheSchemer
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&create_tokens(you(), &ETHERIUM_CELL, 1)),
        Ability::activated(Cost::loyalty(-2))
            .where_x()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::pt_by(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::You),
                    ]))),
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Whose(&Players::You),
                    ]))),
                    PtSigns::PlusMinus,
                )],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::loyalty(-7)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .card()
    .creating(&[&ETHERIUM_CELL, &EMBLEM]);
