//! Review temporary repositories through the same boundary as the CLI.

use anyhow::{Context, Result, ensure};
use async_trait::async_trait;
use core::sync::atomic::{AtomicUsize, Ordering};
use rhema_decision::{
    Answer, DecisionError, DecisionProvider, DecisionRequest, DecisionResponse,
    mock::MockDecisionProvider,
};
use serde_json::Value;
use std::{collections::BTreeMap, fs, path::Path, process::Command, sync::Mutex};
use tempfile::TempDir;
use traits_rs_experimental::{Outcome, Plan};

const SOURCE: &str = "crates/sample/src/lib.rs";

const RULE: &str = ".agents/traits/rust-example.md";

const THESIS: &str =
    "---\nname: rust-example\nsubject: code\nrequirement: be clear\npurpose: readability\n---";

struct Recorder {
    requests: Mutex<Vec<Value>>,
    active: AtomicUsize,
    peak: AtomicUsize,
}

impl Recorder {
    #[inline]
    const fn new() -> Self {
        Self {
            requests: Mutex::new(Vec::new()),
            active: AtomicUsize::new(0),
            peak: AtomicUsize::new(0),
        }
    }

    #[inline]
    fn finish(self) -> Result<Vec<Value>> {
        self.requests
            .into_inner()
            .map_err(|_| anyhow::anyhow!("recorder poisoned"))
    }
}

#[async_trait]
impl DecisionProvider for Recorder {
    #[inline]
    fn kind(&self) -> &'static str {
        "recorder"
    }

    async fn decide(&self, request: &DecisionRequest) -> Result<DecisionResponse, DecisionError> {
        let active = self.active.fetch_add(1, Ordering::SeqCst).saturating_add(1);
        self.peak.fetch_max(active, Ordering::SeqCst);
        tokio::task::yield_now().await;
        self.active.fetch_sub(1, Ordering::SeqCst);

        let answers = request
            .questions
            .keys()
            .map(|name| (name.clone(), fixture::answer("compliant")))
            .collect();

        let snapshot = serde_json::to_value(request).map_err(|err| {
            let reason = err.to_string();

            DecisionError::Invalid(reason)
        })?;

        self.requests
            .lock()
            .map_err(|_| {
                let reason = String::from("recorder poisoned");

                DecisionError::Transport(reason)
            })?
            .push(snapshot);

        Ok(DecisionResponse::new("offline", answers))
    }
}

#[tokio::test]
async fn unchanged_repository_needs_no_provider() -> Result<()> {
    let repo = fixture::repo()?;
    let recorder = Recorder::new();

    let outcome = Plan::load(repo.path(), &[])
        .await?
        .review(&recorder)
        .await?;

    ensure!(outcome == Outcome::NoChanges);
    ensure!(recorder.finish()?.is_empty());

    Ok(())
}

#[tokio::test]
async fn reviews_itself_with_real_rules_and_bounded_parallelism() -> Result<()> {
    let repo = fixture::repo()?;
    let root = repo.path();
    fs::remove_file(root.join(RULE))?;
    let catalog = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.agents/traits");
    let destination = root.join(".agents/traits");

    for entry in fs::read_dir(catalog)? {
        let file = entry?;
        let path = file.path();

        if path.extension().is_some_and(|ext| ext == "md") {
            let copy = destination.join(file.file_name());
            fs::copy(path, copy)?;
        }
    }

    fs::create_dir_all(root.join("tools/traits-rs-experimental/src"))?;
    fs::write(
        root.join("tools/traits-rs-experimental/src/lib.rs"),
        "fn run() {}",
    )?;
    fs::create_dir_all(root.join("packages/demo/test"))?;
    fs::write(root.join("packages/demo/test/demo.ts"), "test code")?;
    let model = Recorder::new();
    let plan = Plan::load(root, &[]).await?;
    let preview = plan.to_string();
    ensure!(preview.contains("tools/traits-rs-experimental/src/lib.rs"));
    ensure!(!preview.contains("fn run()"));
    let outcome = plan.review(&model).await?;
    ensure!(matches!(outcome, Outcome::Reviewed { files: 2, findings } if findings.is_empty()));
    ensure!(model.peak.load(Ordering::SeqCst) == 4);

    let requests = model.finish()?;
    let mut checked = Vec::new();
    let mut bytes: usize = 0;
    ensure!(preview.contains(&format!("{} requests", requests.len())));

    for request in requests {
        let size = serde_json::to_vec(&request)?.len();
        bytes = bytes.saturating_add(size);
        let rust = request.pointer("/state/source/text").context("source")? == "fn run() {}";
        let questions = fixture::questions(&request)?;
        ensure!((1..=16).contains(&questions.len()));
        ensure!(size < 24_000);

        for (name, question) in questions {
            ensure!(rust == name.starts_with("rust-"));
            ensure!(question.get("type").context("question type")? == "choice");
            checked.push(name.clone());
        }
    }

    ensure!(preview.contains(&format!("{bytes} bytes")));
    ensure!(preview.contains(&format!("{} assessments", checked.len())));

    for expected in [
        "rust-model-valid-states",
        "rust-merge-adjacent-imports",
        "rust-limit-nested-calls",
        "rust-require-readable-spacing",
        "test-observable-behavior",
    ] {
        ensure!(
            checked.iter().any(|name| name == expected),
            "missing {expected}"
        );
    }

    ensure!(
        !checked
            .iter()
            .any(|name| name == "bound-and-filter-retries")
    );

    Ok(())
}

#[tokio::test]
async fn pinned_review_uses_commit_blobs_and_preserves_markdown_context() -> Result<()> {
    let repo = fixture::repo()?;
    let root = repo.path();
    let frontmatter = THESIS.replace('\n', "\r\n");
    let document = format!("{frontmatter}\r\n# Title\r\n---\r\n");
    fs::write(root.join(RULE), document)?;
    let base = fixture::git(root, &["rev-parse", "HEAD"])?;
    fs::write(root.join(SOURCE), "committed")?;
    fixture::git(root, &["add", SOURCE])?;
    fixture::git(root, &["commit", "-qm", "change"])?;
    let head = fixture::git(root, &["rev-parse", "HEAD"])?;

    fs::write(root.join(SOURCE), "not committed")?;
    fs::write(root.join("crates/sample/src/other.rs"), "untracked")?;

    let args = ["--base".into(), base, "--commit".into(), head];
    let model = Recorder::new();
    Plan::load(root, &args).await?.review(&model).await?;

    let requests = model.finish()?;
    ensure!(requests.len() == 1);
    let request = requests.first().context("expected pinned file")?;
    ensure!(request.pointer("/state/source/text").context("source")? == "committed");

    let prompt = request
        .pointer("/questions/rust-example/instructions")
        .and_then(Value::as_str)
        .context("missing instructions")?;

    ensure!(
        prompt.contains(r"# Title\r\n---\r\n"),
        "Markdown was changed"
    );

    Ok(())
}

#[tokio::test]
async fn review_uses_the_snapshot_even_if_files_change_after_preflight() -> Result<()> {
    let repo = fixture::repo()?;
    let root = repo.path();
    fs::write(root.join(SOURCE), "original snapshot")?;
    let plan = Plan::load(root, &[]).await?;
    fs::write(root.join(SOURCE), "later edit")?;

    let model = Recorder::new();
    plan.review(&model).await?;
    let requests = model.finish()?;
    let selected = requests.first().context("expected working copy")?;
    ensure!(selected.pointer("/state/source/text").context("source")? == "original snapshot");

    Ok(())
}

#[cfg(unix)]
#[tokio::test]
async fn review_rejects_links_in_the_worktree_and_in_pinned_blobs() -> Result<()> {
    let repo = fixture::repo()?;
    let root = repo.path();
    let base = fixture::git(root, &["rev-parse", "HEAD"])?;
    std::os::unix::fs::symlink(root.join(RULE), root.join(SOURCE))?;
    ensure!(Plan::load(root, &[]).await.is_err());

    fixture::git(root, &["add", SOURCE])?;
    fixture::git(root, &["commit", "-qm", "link"])?;
    let head = fixture::git(root, &["rev-parse", "HEAD"])?;
    let args = ["--base".into(), base, "--commit".into(), head];
    ensure!(Plan::load(root, &args).await.is_err());

    Ok(())
}

#[tokio::test]
async fn coverage_exceptions_and_size_fail_before_a_plan_can_run() -> Result<()> {
    let repo = fixture::repo()?;
    let root = repo.path();
    fs::write(root.join(SOURCE), "ok")?;
    fs::create_dir(root.join("test"))?;
    let other = root.join("test/sample.ts");
    fs::write(&other, "no TS traits")?;
    ensure!(Plan::load(root, &[]).await.is_err());
    fs::remove_file(other)?;

    for bad in [
        "// traits-ignore-file rust-example: no approval",
        &"é".repeat(12_000),
    ] {
        fs::write(root.join("crates/sample/src/z.rs"), bad)?;
        ensure!(Plan::load(root, &[]).await.is_err());
    }

    Ok(())
}

#[tokio::test]
async fn rejects_malformed_catalogs_and_moving_revisions() -> Result<()> {
    let repo = fixture::repo()?;
    let root = repo.path();
    fs::write(root.join(SOURCE), "fn f() {}")?;
    let args = ["--base", "main", "--commit", "HEAD"].map(String::from);
    ensure!(Plan::load(root, &args).await.is_err());

    for bad in [
        format!("\u{feff}{THESIS}"),
        THESIS.replace("\n---", "\n..."),
        THESIS.replace("rust-example", "rust-other"),
        THESIS.replace("be clear", "''"),
        THESIS.replace("be clear", "false"),
        THESIS.replace("code", "code\napplicability: null"),
        THESIS.replace("code", "code\nsubject: again"),
        THESIS.replace("code", "code\nunknown: field"),
        THESIS.replace("code", "code\ncontext: untrusted"),
    ] {
        fs::write(root.join(RULE), &bad)?;
        ensure!(Plan::load(root, &[]).await.is_err(), "accepted {bad}");
    }

    Ok(())
}

#[tokio::test]
async fn only_violation_and_inconclusive_require_review() -> Result<()> {
    let repo = fixture::repo()?;
    let root = repo.path();
    fs::write(root.join(SOURCE), "a\n".repeat(200))?;

    for label in ["compliant", "not-applicable", "violation", "inconclusive"] {
        let reply = MockDecisionProvider::new("test");
        let answers = BTreeMap::from([("rust-example".into(), fixture::answer(label))]);
        let result = DecisionResponse::new("offline", answers);
        reply.push_ok(result.clone()).push_ok(result);
        let outcome = Plan::load(root, &[]).await?.review(&reply).await?;

        let Outcome::Reviewed { files: 1, findings } = outcome else {
            anyhow::bail!("one file was expected");
        };

        if matches!(label, "violation" | "inconclusive") {
            ensure!(findings.len() == 2);
            ensure!(
                findings
                    .last()
                    .context("second excerpt")?
                    .ends_with(&format!("lines 201–201: {label}: rust-example"))
            );
        } else {
            ensure!(findings.is_empty());
        }
    }

    Ok(())
}

#[tokio::test]
async fn incomplete_or_invalid_decisions_are_operational_errors() -> Result<()> {
    let repo = fixture::repo()?;
    let root = repo.path();
    fs::write(root.join(SOURCE), "fn f() {}")?;
    let good = fixture::answer("compliant");
    let mut bad_sum = good.clone();

    if let Answer::Choice { probabilities, .. } = &mut bad_sum {
        probabilities.insert("compliant".into(), 0.8);
    }

    let named = |answer| BTreeMap::from([("rust-example".into(), answer)]);

    for invalid in [
        BTreeMap::new(),
        BTreeMap::from([
            ("rust-example".into(), good.clone()),
            ("extra".into(), good),
        ]),
        named(bad_sum),
        named(fixture::answer("unknown")),
        named(Answer::Noul { noul: 1.0 }),
        named(Answer::Refusal),
    ] {
        let plan = Plan::load(root, &[]).await?;
        let reply = MockDecisionProvider::new("offline");
        reply.push_ok(DecisionResponse::new("test", invalid));
        ensure!(plan.review(&reply).await.is_err());
    }

    Ok(())
}

mod fixture {
    use super::{Answer, Command, Context, Path, RULE, Result, THESIS, TempDir, Value, ensure, fs};

    pub fn repo() -> Result<TempDir> {
        let tmp = tempfile::tempdir()?;
        let dir = tmp.path();
        fs::create_dir_all(dir.join(".agents/traits"))?;
        fs::create_dir_all(dir.join("crates/sample/src"))?;
        fs::write(dir.join(RULE), THESIS)?;
        git(dir, &["init", "-q", "-b", "main"])?;
        git(dir, &["commit", "--allow-empty", "-qm", "base"])?;

        Ok(tmp)
    }

    pub fn git(dir: &Path, args: &[&str]) -> Result<String> {
        let output = Command::new("git")
            .current_dir(dir)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .args([
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.invalid",
            ])
            .args(args)
            .output()?;

        ensure!(output.status.success(), "git failed: {args:?}");
        let stdout = String::from_utf8(output.stdout)?;
        let revision = stdout.trim().to_owned();

        Ok(revision)
    }

    #[inline]
    pub fn questions(request: &Value) -> Result<&serde_json::Map<String, Value>> {
        request
            .get("questions")
            .and_then(Value::as_object)
            .context("missing questions")
    }

    pub fn answer(label: &str) -> Answer {
        let labels = ["compliant", "not-applicable", "violation", "inconclusive"];

        let probabilities = labels
            .into_iter()
            .map(|key| {
                let probability = if key == label { 1.0 } else { 0.0 };

                (key.to_owned(), probability)
            })
            .collect();

        Answer::Choice {
            choice: label.into(),
            confidence: 1.0,
            probabilities,
        }
    }
}
