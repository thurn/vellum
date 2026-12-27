// Generated from the card store by `just card header`: notes go below the end marker.
//! Send to Sleep {1}{U}
//! Instant
//!
//! Tap up to two target creatures.
//! Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, those
//! creatures don't untap during their controllers' next untap steps.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SendToSleep
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            if_then(spell_mastery(), &skip_next_untap(target())),
        ]))])
    .flavor_words(&[FlavorWord::last(0, "Spell mastery")])
    .card();
