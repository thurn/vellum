// Generated from the card store by `just card header`: notes go below the end marker.
//! Find {B/G}{B/G}
//! Sorcery
//!
//! Return up to two target creature cards from your graveyard to your hand.
//!
//! Finality {4}{B}{G}
//! Sorcery
//!
//! You may put two +1/+1 counters on a creature you control. Then all creatures get -4/-4 until end
//! of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::FindFinality,
    PrintedShape::Find,
    &[
        Printed::Find.abilities(&[Ability::spell()
            .target(&TargetSpec::up_to(
                2,
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target()))]),
        Printed::Finality
            .abilities(&[Ability::spell().effect(&sequence(&[
                sequence(&[
                    may_choose(
                        you(),
                        cards_in(Zone::Battlefield, &you(), Filter::Types(Types::CREATURE)),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    add_counters(those(), CounterKind::PlusOne, 2),
                ]),
                modify(
                    permanents(Filter::Types(Types::CREATURE)),
                    &[Modification::ModifyPt(-4, -4)],
                    Duration::EndOfTurn,
                ),
            ]))])
            .wordings(&[Wording::of(0).joined(&[Join::StopThen])]),
    ],
);

