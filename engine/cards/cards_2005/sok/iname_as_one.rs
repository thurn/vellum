// Generated from the card store by `just card header`: notes go below the end marker.
//! Iname as One {8}{B}{B}{G}{G}
//! Legendary Creature — Spirit, 8/8
//!
//! When Iname as One enters, if you cast it from your hand, you may search your library for a
//! Spirit permanent card, put it onto the battlefield, then shuffle.
//! When Iname as One dies, you may exile it. If you do, return target Spirit permanent card from
//! your graveyard to the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SPIRIT_PERMANENT: Filter = Filter::All(&[
    Filter::Types(Types::PERMANENT),
    Filter::Subtype(Subtype::Spirit),
]);

pub static CARD: CardDef = Printed::InameAsOne
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::CastFrom(Objects::This, Zone::Hand))
            .effect(&may(
                you(),
                &search(you(), SPIRIT_PERMANENT, Found::OntoBattlefield),
            )),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Subtype(Subtype::Spirit),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&sequence(&[
                may(you(), &exile(Objects::TriggeredOnIn(Zone::Graveyard))),
                if_then(Condition::Did, &return_to_battlefield(target())),
            ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
