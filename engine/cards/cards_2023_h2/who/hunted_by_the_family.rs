// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunted by The Family {5}{U}{U}
//! Sorcery
//!
//! Choose up to four target creatures you don't control. For each of them, that creature's
//! controller faces a villainous choice — That creature becomes a 1/1 white Human creature and
//! loses all abilities, or you create a token that's a copy of it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::HuntedByTheFamily
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            4,
            TargetKind::Permanent,
            Filter::All(&[creature(), Filter::Not(&yours())]),
        ))
        .effect(&for_each_object(
            target(),
            &villainous_choice(
                Players::ControllerOf(Objects::Each),
                &[
                    modify(
                        Objects::Each,
                        &[
                            Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
                            Modification::SetColors(Colors::WHITE),
                            Modification::SetTypes(Types::CREATURE),
                            Modification::SetSubtype(Subtype::Human),
                            Modification::LoseAllAbilities,
                        ],
                        Duration::Indefinite,
                    ),
                    create_copy(you(), Objects::Each),
                ],
            ),
        ))])
    .card();
