// Generated from the card store by `just card header`: notes go below the end marker.
//! Ichorid {3}{B}
//! Creature — Horror, 3/1
//!
//! Haste
//! At the beginning of the end step, sacrifice this creature.
//! At the beginning of your upkeep, if this card is in your graveyard, you may exile a black
//! creature card other than this card from your graveyard. If you do, return this card to the
//! battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const IN_GRAVEYARD: Condition = Condition::Is(Objects::This, Filter::InZone(Zone::Graveyard));

pub static CARD: CardDef = Printed::Ichorid
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .effect(&sacrifice(this())),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .in_graveyard()
            .only_if(&IN_GRAVEYARD)
            .effect(&sequence(&[
                may_choose(
                    you(),
                    cards_in(
                        Zone::Graveyard,
                        &Players::You,
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Colors(Colors::BLACK),
                            Filter::Not(&Filter::OneOf(&Objects::This)),
                        ]),
                    ),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                exile(those()),
                if_then(Condition::Did, &return_to_battlefield(this())),
            ])),
    ])
    .card();
