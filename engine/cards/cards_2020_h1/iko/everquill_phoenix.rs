// Generated from the card store by `just card header`: notes go below the end marker.
//! Everquill Phoenix {2}{R}{R}
//! Creature — Phoenix, 4/4
//!
//! Mutate {3}{R} (If you cast this spell for its mutate cost, put it over or under target non-Human
//! creature you own. They mutate into the creature on top plus all abilities from under it.)
//! Flying
//! Whenever this creature mutates, create a red artifact token named Feather with "{1}, Sacrifice
//! this token: Return target Phoenix card from your graveyard to the battlefield tapped."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const RETURNED_TAPPED: PutOnto = PutOnto {
    tapped: true,
    ..onto_battlefield(target())
};

static FEATHER: CardDef = card(
    "Feather",
    &[Token::Feather.abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::SACRIFICE],
    ))
    .target(&TargetSpec::one(
        TargetKind::GraveyardCard,
        Filter::All(&[
            Filter::Subtype(Subtype::Phoenix),
            Filter::Whose(&Players::You),
        ]),
    ))
    .effect(&put_onto_battlefield(&RETURNED_TAPPED))])],
);

pub static CARD: CardDef = Printed::EverquillPhoenix
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::MUTATES).effect(&create_tokens(you(), &FEATHER, 1)),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Human)),
                Filter::Owned(&Players::You),
            ])))
            .effect(&Effect::Mutate(target())),
    ])
    .casting(&[CastingOption::mutate(mana("{3}{R}"), 1)])
    .card()
    .creating(&[&FEATHER]);
