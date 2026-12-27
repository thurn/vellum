// Generated from the card store by `just card header`: notes go below the end marker.
//! Sorin, Lord of Innistrad {2}{W}{B}
//! Legendary Planeswalker — Sorin, loyalty 3
//!
//! +1: Create a 1/1 black Vampire creature token with lifelink.
//! −2: You get an emblem with "Creatures you control get +1/+0."
//! −6: Destroy up to three target creatures and/or other planeswalkers. Return each card put into a
//! graveyard this way to the battlefield under your control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static VAMPIRE: CardDef = Token::VampireToken.keywords(Keywords::LIFELINK).card();
pub static EMBLEM: CardDef = card(
    "Sorin, Lord of Innistrad Emblem",
    &[Face::EMPTY.abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 0)],
    })])],
);

/// "Creatures and/or other planeswalkers": Sorin can be a target only while he is a creature.
const CREATURES_OR_OTHER_PLANESWALKERS: Filter = Filter::AnyOf(&[
    creature(),
    Filter::All(&[
        Filter::Types(Types::PLANESWALKER),
        Filter::Not(&Filter::OneOf(&this())),
    ]),
]);

pub static CARD: CardDef = Printed::SorinLordOfInnistrad
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&create_tokens(you(), &VAMPIRE, 1)),
        Ability::activated(Cost::loyalty(-2)).effect(&get_emblem(you(), &EMBLEM)),
        Ability::activated(Cost::loyalty(-6))
            .target(&TargetSpec::up_to(
                3,
                TargetKind::Permanent,
                CREATURES_OR_OTHER_PLANESWALKERS,
            ))
            .effect(&sequence(&[
                destroy(target()),
                put_onto_battlefield(&onto_battlefield_under(Objects::DestroyedBySpell, you())),
            ])),
    ])
    .card()
    .creating(&[&VAMPIRE, &EMBLEM]);
