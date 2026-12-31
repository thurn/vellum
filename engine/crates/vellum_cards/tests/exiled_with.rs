//! "Cards exiled with this" (see CR 607.2a): the abilities that exile them and those that refer
//! to them.

use vellum_card::{Behavior, Effect, KeywordEffect, LentFrom, Modification};
use vellum_cards::CARDS;

/// A plain exile links nothing, so a card that later reads "exiled with this" finds no card (see
/// CR 607.2a): "The second ability refers only to cards in the exile zone that were put there as a
/// result of an instruction to exile them in the first ability."
#[test]
fn a_card_that_reads_its_exiled_cards_links_what_it_exiles() {
    let unlinked: Vec<&str> = (CARDS.cards().iter())
        .filter(|def| {
            def.faces.iter().any(|face| {
                let lends = face.abilities.iter().any(|ability| {
                    ability.layer().is_some_and(|layer| {
                        layer.modifications.iter().any(|modification| {
                            matches!(modification, Modification::Lend(lent)
                                if matches!(lent.from, LentFrom::ExiledWithThis(_)))
                        })
                    })
                });
                let targets = (face.abilities.iter())
                    .any(|ability| ability.targets().iter().any(|spec| spec.with_this));
                let does = |test: fn(&Effect) -> bool| {
                    face.abilities.iter().any(|ability| {
                        matches!(ability.body(), Behavior::Data(effect) if effect.any(&test))
                    })
                };
                // A face that also links what it exiles may exile other cards unlinked.
                (lends || targets || face.reads_exiled_with())
                    && does(|step| matches!(step, Effect::Exile(_)))
                    && !does(|step| {
                        matches!(
                            step,
                            Effect::ExileLinked(_)
                                | Effect::Keyword(KeywordEffect::LinkExiled { .. })
                        )
                    })
            })
        })
        .map(|def| def.name)
        .collect();
    assert!(unlinked.is_empty(), "use `exile_linked`: {unlinked:?}");
}
