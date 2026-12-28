//! Remember the outcome of a listing a foreign host had to make locally.
use super::super::Foreign;
use super::{
    Arc, CheckRun, Checks, Context, Family, Kept, ListError, Listing, ListingKey, OpenTree,
    PoisonError, RunOptions,
};

impl Checks {
    /// [`Checks::list`], except that for a family this machine does not run the outcome is kept
    /// for the family's current inputs, and a later call with the same inputs gets it back
    /// without building or running anything.
    #[allow(clippy::too_many_arguments)]
    pub(in crate::checks) fn list_remembering_foreign(
        &self,
        ctx: &Context,
        tree: &OpenTree,
        (name, family): (&str, &Family),
        options: &RunOptions,
        run: &mut CheckRun,
        key: Option<ListingKey>,
        kept: Option<(ListingKey, Arc<Kept>)>,
        scope: Option<&[String]>,
    ) -> std::result::Result<Listing, ListError> {
        // A listing of some packages is not the family's listing for its inputs.
        let foreign = scope.is_none() && !self.families().any(|(own, _)| own == name);
        let hash = key.as_ref().filter(|_| foreign).map(|k| k.hash.clone());
        let Some(hash) = hash else {
            if let (Some(key), None, Some(scope)) = (&key, &kept, scope) {
                let key = key.clone();
                return self.list_scope(ctx, tree, (name, family), options, run, key, scope);
            }
            return self.list(ctx, tree, name, family, options, run, key, kept, scope);
        };
        let remembered = self
            .foreign_listings
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(name)
            .filter(|(seen, _)| *seen == hash)
            .map(|(_, outcome)| outcome.clone());
        if let Some(outcome) = remembered {
            return match outcome {
                Foreign::Listed(listing) => Ok(listing),
                Foreign::Failed(failure, builds) => {
                    run.build_failures.extend(builds);
                    Err(failure)
                }
            };
        }
        let before = run.build_failures.len();
        let result = self.list(ctx, tree, name, family, options, run, key, kept, None);
        let outcome = match &result {
            Err(ListError::Deadline) => return result,
            // Nor is the failure of a listing that was ended worth remembering.
            Err(_) if crate::steps::leave::left() => return result,
            Ok(listing) => Foreign::Listed(listing.clone()),
            Err(failure) => Foreign::Failed(failure.clone(), run.build_failures[before..].to_vec()),
        };
        self.foreign_listings
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(name.to_owned(), (hash, outcome));
        result
    }

    /// Forgets what listing a family this machine does not run came to.
    pub(in crate::checks) fn forget_foreign(&self, name: &str) {
        let mut foreign = self
            .foreign_listings
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        foreign.remove(name);
    }
}
