// Generated from the card store by `just card header`: notes go below the end marker.
//! Doric, Nature's Warden {3}{G}
//! Legendary Creature — Tiefling Druid, 3/3
//!
//! Vigilance
//! When Casal enters, search your library for a Forest card, put it onto the battlefield tapped,
//! then shuffle.
//! Whenever Casal attacks, you may pay {1}{G}. If you do, transform her.
//!
//! Doric, Owlbear Avenger
//! Legendary Creature — Bird Bear, 6/6
//!
//! Vigilance, trample
//! When this creature transforms into Casal, Pathbreaker Owlbear, other legendary creatures you
//! control get +2/+2 and gain trample until end of turn.
//! At the beginning of your upkeep, transform Casal.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::DoricNaturesWarden,
    PrintedShape::DoricNaturesWarden,
    &[
        Printed::DoricNaturesWarden
            .keywords(Keywords::VIGILANCE)
            .abilities(&[
                when_enters(&search(
                    you(),
                    Filter::Subtype(Subtype::Forest),
                    Found::OntoBattlefieldTapped,
                )),
                whenever_attacks(&sequence(&[
                    may_pay(you(), mana("{1}{G}")),
                    if_then(if_you_do(), &transform(this())),
                ])),
            ]),
        Printed::DoricOwlbearAvenger
            .keywords(Keywords::VIGILANCE.union(Keywords::TRAMPLE))
            .abilities(&[
                Ability::triggered(&Trigger::transforms(vellum_card::Subject::This)).effect(
                    &modify(
                        Objects::Other(&permanents(Filter::All(&[
                            creature(),
                            yours(),
                            Filter::Supertypes(Supertypes::LEGENDARY),
                        ]))),
                        &[
                            Modification::ModifyPt(2, 2),
                            Modification::AddKeywords(Keywords::TRAMPLE),
                        ],
                        Duration::EndOfTurn,
                    ),
                ),
                Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                    .effect(&transform(this())),
            ]),
    ],
);
