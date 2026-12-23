// Generated from the card store by `just card header`: notes go below the end marker.
//! Symbiote Spider-Man {2}{U/B}
//! Legendary Creature — Symbiote Spider Hero, 2/4
//!
//! Whenever this creature deals combat damage to a player, look at that many cards from the top of
//! your library. Put one of them into your hand and the rest into your graveyard.
//! Find New Host — {2}{U/B}, Exile this card from your graveyard: Put a +1/+1 counter on target
//! creature you control. It gains this card's other abilities. Activate only as a sorcery.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Find New Host" is the last ability, so the other one is what it gives.
pub static CARD: CardDef = Printed::SymbioteSpiderMan
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Carried,
            take: taken_into_hand(1),
            top: 0,
            top_optional: false,
            rest: LibraryRest::Graveyard,
        }),
        Ability::activated(Cost::of(
            mana("{2}{U/B}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .in_graveyard()
        .target(&TargetSpec::permanent(Filter::All(&[creature(), yours()])))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            modify(target(), &[Modification::GrantOthers], Duration::Indefinite),
        ]))
        .as_a_sorcery(),
    ])
    .grants_its_others()
    .flavor_words(&[FlavorWord::new(1, "Find New Host")])
    .card();
