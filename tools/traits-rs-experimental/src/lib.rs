//! Prepare a review from a trusted local catalog, then inject a decision provider.
//!
//! ```no_run
//! use rhema_decision::DecisionProvider;
//! use std::path::Path;
//! use traits_rs_experimental::{Outcome, Plan};
//!
//! async fn review_at(root: &Path, provider: &dyn DecisionProvider) -> anyhow::Result<Outcome> {
//!     let plan = Plan::load(root, &[]).await?;
//!
//!     plan.review(provider).await
//! }
//! ```

use anyhow::Result;
use core::fmt;
use futures_util::{StreamExt, TryStreamExt, stream};
use rhema_decision::DecisionProvider;
use std::path::Path;

mod catalog;

mod changes;

mod decisions;

const MAX_IN_FLIGHT: usize = 4;

/// The outcome of a successful invocation. Operational failures are errors.
///
/// ```
/// use traits_rs_experimental::Outcome;
///
/// fn needs_attention(outcome: &Outcome) -> bool {
///     match outcome {
///         Outcome::NoChanges => false,
///         Outcome::Reviewed { findings, .. } => !findings.is_empty(),
///     }
/// }
///
/// assert!(!needs_attention(&Outcome::NoChanges));
/// ```
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// No eligible files were changed.
    ///
    /// ```
    /// use traits_rs_experimental::Outcome;
    ///
    /// let clean = Outcome::Reviewed { files: 1, findings: vec![] };
    /// assert_ne!(clean, Outcome::NoChanges);
    /// ```
    NoChanges,
    /// All selected files were assessed.
    ///
    /// ```
    /// use traits_rs_experimental::Outcome;
    ///
    /// let outcome = Outcome::Reviewed { files: 2, findings: vec![] };
    ///
    /// if let Outcome::Reviewed { files, findings } = outcome {
    ///     println!("{files} files, {} findings", findings.len());
    /// }
    /// ```
    Reviewed {
        /// Number of files, not excerpts or model requests.
        ///
        /// ```
        /// use traits_rs_experimental::Outcome;
        ///
        /// # let outcome = Outcome::Reviewed { files: 3, findings: vec![] };
        /// let count = match outcome {
        ///     Outcome::NoChanges => 0,
        ///     Outcome::Reviewed { files, .. } => files,
        /// };
        ///
        /// assert_eq!(count, 3);
        /// ```
        files: usize,
        /// Violations and inconclusive assessments, without source text.
        ///
        /// ```
        /// use traits_rs_experimental::Outcome;
        ///
        /// # let findings = vec!["first".into(), "second".into()];
        /// # let outcome = Outcome::Reviewed { files: 1, findings };
        /// let report = match outcome {
        ///     Outcome::NoChanges => String::new(),
        ///     Outcome::Reviewed { findings, .. } => findings.join("\n"),
        /// };
        ///
        /// # assert_eq!(report, "first\nsecond");
        /// ```
        findings: Vec<String>,
    },
}

/// A snapshot of all work. Displaying it previews paths and cost without sending source.
///
/// ```no_run
/// use std::path::Path;
/// use traits_rs_experimental::Plan;
///
/// # async fn preview() -> anyhow::Result<()> {
/// let plan = Plan::load(Path::new("."), &[]).await?;
/// println!("{plan}");
/// # Ok(())
/// # }
/// ```
pub struct Plan {
    paths: Vec<String>,
    batches: Vec<decisions::Batch>,
}

impl Plan {
    /// Select working changes or `--base SHA --commit SHA` blobs relative to their merge base.
    /// The trait catalog always comes from the local checkout, not the proposed commit.
    ///
    /// ```no_run
    /// use std::path::Path;
    /// use traits_rs_experimental::Plan;
    ///
    /// # async fn example() -> anyhow::Result<()> {
    /// let selection = ["--base".into(), "release".into()];
    /// let plan = Plan::load(Path::new("."), &selection).await?;
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// # Errors
    /// Rejects invalid revisions, unsafe inputs, missing coverage and oversized questions.
    pub async fn load(dir: &Path, args: &[String]) -> Result<Self> {
        let dir = dir.to_owned();
        let args = args.to_owned();

        tokio::task::spawn_blocking(move || Self::prepare(&dir, &args)).await?
    }

    fn prepare(dir: &Path, args: &[String]) -> Result<Self> {
        let root = changes::root(dir)?;
        let sources = changes::load(&root, args)?;
        let catalog = catalog::Catalog::load(&root)?;
        let mut paths = Vec::with_capacity(sources.len());
        let mut batches = Vec::new();

        for (path, text) in sources {
            let active = catalog.select(&path, &text)?;
            decisions::plan(&path, &text, &active, &mut batches)?;
            paths.push(path);
        }

        Ok(Self { paths, batches })
    }

    /// Submit at most four requests at once, reporting findings in source order.
    ///
    /// ```no_run
    /// use rhema_decision::DecisionProvider;
    /// use traits_rs_experimental::{Outcome, Plan};
    ///
    /// async fn check(plan: Plan, provider: &dyn DecisionProvider) -> anyhow::Result<bool> {
    ///     let outcome = plan.review(provider).await?;
    ///
    ///     match outcome {
    ///         Outcome::NoChanges => Ok(true),
    ///         Outcome::Reviewed { findings, .. } => Ok(findings.is_empty()),
    ///     }
    /// }
    /// ```
    ///
    /// # Errors
    /// Stops on a failed request or invalid assessment. In-flight requests may have been billed.
    pub async fn review(self, model: &dyn DecisionProvider) -> Result<Outcome> {
        let files = self.paths.len();

        if files == 0 {
            return Ok(Outcome::NoChanges);
        }

        let indexed_batches = self.batches.into_iter().enumerate();

        let mut groups: Vec<_> = stream::iter(indexed_batches)
            .map(|(index, batch)| async move {
                let findings = batch.assess(model).await?;

                anyhow::Ok((index, findings))
            })
            .buffer_unordered(MAX_IN_FLIGHT)
            .try_collect()
            .await?;

        groups.sort_unstable_by_key(|(index, _)| *index);
        let findings = groups.into_iter().flat_map(|(_, group)| group).collect();

        Ok(Outcome::Reviewed { files, findings })
    }
}

impl fmt::Display for Plan {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for path in &self.paths {
            writeln!(f, "  {path:?}")?;
        }

        let assessments: usize = self.batches.iter().map(decisions::Batch::count).sum();
        let bytes: usize = self.batches.iter().map(decisions::Batch::bytes).sum();

        write!(
            f,
            "{} files, {assessments} assessments, {} requests, {bytes} bytes of JSON before provider framing",
            self.paths.len(),
            self.batches.len()
        )
    }
}
