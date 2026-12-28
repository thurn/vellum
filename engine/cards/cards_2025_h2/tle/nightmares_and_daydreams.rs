// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightmares and Daydreams {2}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I, II, III — Until your next turn, whenever you cast an instant or sorcery spell, target player
//! mills cards equal to that spell's mana value.
//! IV — Draw a card. If a graveyard has twenty or more cards in it, draw three cards instead.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NightmaresAndDaydreams
    .abilities(&[
        Ability::chapters::<1, 3>().effect(&grant_trigger(2)),
        Ability::chapter(4).effect(&if_else(
            Condition::Compare(
                Amount::Most(
                    Players::EachPlayer,
                    &Amount::Count(&graveyard_of(&Players::You)),
                ),
                Comparison::AtLeast,
                Amount::Fixed(20),
            ),
            &draw(you(), 3),
            &draw(you(), 1),
        )),
        Ability::triggered(
            &Trigger::casts(Players::You, instant_or_sorcery()).until(Duration::UntilYourNextTurn),
        )
        .target(&TargetSpec::player())
        .effect(&Effect::Mill {
            player: target_player(),
            count: Amount::ManaValue(Objects::TriggeredOn),
        }),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Spell))]),
        Wording::of(1).refers(&[(0, Reference::It)]),
    ])
    .flavor_words(&[FlavorWord::instead_if(1, "")])
    .card();
