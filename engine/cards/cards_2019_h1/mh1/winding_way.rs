// Generated from the card store by `just card header`: notes go below the end marker.
//! Winding Way {1}{G}
//! Sorcery
//!
//! Choose creature or land. Reveal the top four cards of your library. Put all cards of the chosen
//! type revealed this way into your hand and the rest into your graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THEM: Objects = Objects::RevealedBy(&Players::You);
const CREATURE_OR_LAND: Filter = Filter::Types(Types::CREATURE.union(Types::LAND));
const CHOSEN: Filter = Filter::Chosen(ChosenKind::CardType);

pub static CARD: CardDef = Printed::WindingWay
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_type_among(you(), &CREATURE_OR_LAND),
        reveal(top_of_library(&Players::You, 4)),
        return_to_hand(matching(&THEM, CHOSEN)),
        put_into_graveyard(matching(&THEM, Filter::Not(&CHOSEN))),
    ]))])
    .card();
