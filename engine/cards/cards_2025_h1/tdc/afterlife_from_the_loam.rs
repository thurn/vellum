// Generated from the card store by `just card header`: notes go below the end marker.
//! Afterlife from the Loam {5}{B}{B}{B}
//! Sorcery
//!
//! Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
//! For each player, choose up to one target creature card in that player's graveyard. Put those
//! cards onto the battlefield under your control. They're Zombies in addition to their other types.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AfterlifeFromTheLoam
    .keywords(Keywords::DELVE)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_one(TargetKind::GraveyardCard, creature()).for_each_player())
        .effect(&sequence(&[
            put_onto_battlefield(&onto_battlefield_under(target(), you())),
            modify(
                those(),
                &[Modification::AddSubtypeWord(vellum_card::SubtypeWord::new(
                    Subtype::Zombie,
                ))],
                Duration::Indefinite,
            ),
        ]))])
    .card();
