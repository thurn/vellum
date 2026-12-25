// Generated from the card store by `just card header`: notes go below the end marker.
//! Stone of Erech {1}
//! Legendary Artifact
//!
//! If a creature an opponent controls would die, exile it instead.
//! {2}, {T}, Sacrifice Stone of Erech: Exile target player's graveyard. Draw a card.
// End of the generated card header.
// Provisional (unread 7646b44ec5ad, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StoneOfErech
    .abilities(&[
        Ability::replacing(&Replacement::put_into(
            &Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
                Filter::InZone(Zone::Battlefield),
            ]),
            Zone::Graveyard,
            Zone::Exile,
        )),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                exile(graveyard_of(&target_player())),
                draw(you(), 1),
            ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(0, Reference::It)]),
        Wording::of(1).joined(&[Join::Stop]),
    ])
    .card();
