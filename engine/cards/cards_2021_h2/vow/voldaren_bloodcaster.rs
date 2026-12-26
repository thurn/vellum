// Generated from the card store by `just card header`: notes go below the end marker.
//! Voldaren Bloodcaster {1}{B}
//! Creature — Vampire Wizard, 2/1
//!
//! Flying
//! Whenever this creature or another nontoken creature you control dies, create a Blood token.
//! (It's an artifact with "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
//! Whenever you create a Blood token, if you control five or more Blood tokens, transform this
//! creature.
//!
//! Bloodbat Summoner
//! Creature — Vampire Wizard, 3/3
//!
//! Flying
//! At the beginning of combat on your turn, up to one target Blood token you control becomes a 2/2
//! black Bat creature with flying and haste in addition to its other types.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::BLOOD;

const BLOOD_TOKEN: Filter = Filter::All(&[Filter::Subtype(Subtype::Blood), Filter::Token]);
const CREATURE_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Not(&Filter::Token),
        creature(),
        yours(),
    ])),
);
const MAKES_BLOOD: Trigger = Trigger::creates_token(Players::You, BLOOD_TOKEN);

pub static CARD: CardDef = card_with_shape(
    Card::VoldarenBloodcaster,
    PrintedShape::VoldarenBloodcaster,
    &[
        Printed::VoldarenBloodcaster
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::triggered(&CREATURE_DIES).effect(&create_tokens(you(), &BLOOD, 1)),
                Ability::triggered(&MAKES_BLOOD)
                    .only_if(&Condition::Compare(
                        Amount::Count(&permanents(Filter::All(&[BLOOD_TOKEN, yours()]))),
                        Comparison::AtLeast,
                        Amount::Fixed(5),
                    ))
                    .effect(&transform(this())),
            ]),
        Printed::BloodbatSummoner
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::triggered(&Trigger::step(
                TurnStep::BeginningOfCombat,
                Players::You,
            ))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[BLOOD_TOKEN, yours()]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
                    Modification::SetColors(Colors::BLACK),
                    Modification::AddTypes(Types::CREATURE),
                    Modification::AddSubtype(Subtype::Bat),
                    Modification::AddKeywords(Keywords::FLYING.union(Keywords::HASTE)),
                ],
                Duration::Indefinite,
            ))]),
    ],
)
.creating(&[&BLOOD]);
