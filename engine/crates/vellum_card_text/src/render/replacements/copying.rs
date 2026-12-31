//! "You may have this creature enter as a copy of any creature on the battlefield", with what
//! follows if it does, and the counters of a permanent that wasn't cast from a hand.

use super::super::Ctx;
use super::super::filters::Kind;
use crate::CounterKind;
use crate::ability::Ability;
use crate::continuous::Rewrite;
use crate::effect::Amount;
use crate::filter::Filter;
use crate::ids::Zone;

impl Ctx {
    /// The clauses of a [`Rewrite::EnterAsCopy`]. Nothing for any other rewrite.
    pub(super) fn enters_as_copy(
        &mut self,
        this: &str,
        rewrite: Rewrite,
        ability: &Ability,
    ) -> Vec<String> {
        let Rewrite::EnterAsCopy {
            of,
            zone,
            tapped,
            except,
            when_you_do,
            duration,
            type_counters,
        } = rewrite
        else {
            return Vec::new();
        };
        let mut copy = self.enter_as_copy(*of, zone, tapped, except, duration);
        if ability.is_only_if_embalmed() {
            let condition = format!(", except if {this} was embalmed, ");
            copy = (copy.replacen(", except ", &condition, 1)).replacen(
                "it has no mana cost",
                "the token has no mana cost",
                1,
            );
        }
        let mut clauses = vec![super::super::copies::with_type_counters(
            copy,
            type_counters,
        )];
        if let Some(linked) = when_you_do {
            // What that ability calls the object it carries is what was copied.
            let noun = self.noun(*of, Kind::Permanent).singular(Kind::Permanent);
            let copied = format!("the copied {noun}");
            let mut after: Vec<String> = Vec::new();
            let said = self.reflexive_after(None, linked, true);
            // A card copied where it lies stays "that card".
            let permanent = zone == Zone::Battlefield;
            for clause in said {
                let rest = clause.strip_prefix("that card ").filter(|_| permanent);
                match (after.last_mut(), rest) {
                    // "Tap the copied creature and it doesn't untap ...".
                    (Some(last), Some(rest)) => {
                        *last = format!("{last} and it {rest}");
                    }
                    _ if permanent => after.push(clause.replacen("that card", &copied, 1)),
                    _ => after.push(clause),
                }
            }
            clauses.extend(after);
        }
        clauses
    }

    /// "Each nontoken creature that wasn't cast from your hand enters with ...".
    pub(super) fn not_cast_enter_with_counters(
        &mut self,
        objects: Filter,
        kind: CounterKind,
        n: Amount,
    ) -> String {
        let mut text = self.each_enters_with_counters(objects, kind, n);
        if let Some(rest) = text.strip_prefix("each ") {
            if let Some((subj, tail)) = rest.split_once(" enters with ") {
                text = format!("each {subj} that wasn't cast from your hand enters with {tail}");
            }
        } else if let Some((subj, tail)) = text.split_once(" enters with ") {
            text = format!("{subj} that wasn't cast from your hand enters with {tail}");
        }
        text
    }
}
