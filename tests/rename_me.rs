//! @file rename_me.rs
//! @brief HDT integration suite (Generator mode) covering TST-033,
//!        TST-034, and TST-044 for the one-shot template instantiation
//!        script `scripts/rename-me.sh` (PRJ-010, DES-061 to DES-069,
//!        DES-105 to DES-109).
//! @details HDT static-analysis artifact (Generator mode, section 7.1):
//!          - UUTs and levels: L3 = `scripts/rename-me.sh` executed
//!            end-to-end as one script-level unit (bash orchestration of
//!            find, grep, sed, mv, and rm; no internal functions under
//!            `src/` exist to level further).
//!          - External dependencies isolated: filesystem (the UUT operates
//!            only on a disposable working-tree copy under the ignored
//!            `temp/` scratch root of the repository; the tracked tree is
//!            never mutated and the sandbox is removed on every path),
//!            process spawn (`Command` with captured stdout and stderr),
//!            network (none; the script invokes no network tooling), wall
//!            clock (unneeded; each sandbox name uses the worker pid plus a
//!            serial number).
//!          - Determinism: fixed parameter vectors whose target values
//!            carry no source substring; the template copy skips `.git`,
//!            `temp`, and `target`, mirroring the script's own prune
//!            contract.
//!          - Execution plan (dev signal): `cargo test --test rename_me`
//!            from the project root; the full suite command `cargo test`
//!            keeps this module alongside the CLI suite.
//!          - Quality checklist: deterministic, isolated, explicit expected
//!            outcomes, happy + boundary + error coverage of the UUT.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU32, Ordering};

/// @brief Repository root of the tracked template.
const REPO_ROOT: &str = env!("CARGO_MANIFEST_DIR");

/// @brief Tracked script under test.
const SCRIPT_PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/rename-me.sh");

/// @brief Ignored scratch root hosting the disposable template copies.
const TEMP_ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/temp");

/// @brief Byte-exact source-string oracle duplicated from the SRS
///        rename-instantiation mapping (TST-034) to keep the assertion set
///        independent from the implementation constants.
const SOURCE_STRINGS: [&str; 6] = [
    "Francesco Rolando",
    "GitHub template for Rust app",
    "githubtemplaterust",
    "templaterust",
    "Ogekuri",
    "GitHub-Template-Rust",
];

/// @brief Optional-parameter source strings preserved on omission (DES-063).
const OPTIONAL_SOURCE_STRINGS: [&str; 2] = ["Francesco Rolando", "Ogekuri"];

/// @brief Exact change-request removal text mandated by DES-109; the
///        successful script run must print it verbatim on stdout.
const CHANGE_REQUEST_TEXT: &str =
    "/req-change Remove the script scripts/rename-me.sh, its requirements, and all related tests.";

/// @brief Render the exact stdout evidence line of one verified-absent
///        source string (DES-105, TST-044).
/// @param source Active source string reported as absent.
/// @return Byte-exact expected stdout evidence line.
fn expected_evidence_line(source: &str) -> String {
    format!(
        "==> [VERIFY] OK: no occurrence of \"{source}\" remains in contents, filenames, or paths."
    )
}

/// @brief Target identity values of the complete-rename vector; none of
///        them contains any source string as a substring.
const RENAMED_DESCRIPTION: &str = "Deep space telemetry toolkit";
/// @brief Target program name of the rename vectors.
const RENAMED_PROGRAM: &str = "novaprobe";
/// @brief Target short name of the rename vectors.
const RENAMED_SHORTNAME: &str = "nova";
/// @brief Target repository name of the rename vectors.
const RENAMED_REPOSITORY: &str = "Nova-Probe-Repo";
/// @brief Target publish name of the rename vectors.
const RENAMED_PUBLISHNAME: &str = "novaprobe-crates";
/// @brief Target author of the complete-rename vector.
const RENAMED_AUTHOR: &str = "Mario Rossi";
/// @brief Target owner of the complete-rename vector.
const RENAMED_OWNER: &str = "TestOwner";

/// @brief Complete rename parameter vector (TST-033): all seven parameters.
const COMPLETE_RENAME_PARAMETERS: [&str; 14] = [
    "--description",
    RENAMED_DESCRIPTION,
    "--program",
    RENAMED_PROGRAM,
    "--shortname",
    RENAMED_SHORTNAME,
    "--repository",
    RENAMED_REPOSITORY,
    "--publishname",
    RENAMED_PUBLISHNAME,
    "--author",
    RENAMED_AUTHOR,
    "--owner",
    RENAMED_OWNER,
];

/// @brief Mandatory-only parameter vector (DES-063 boundary): `--author`
///        and `--owner` omitted, so their source strings must survive.
const MANDATORY_ONLY_PARAMETERS: [&str; 10] = [
    "--description",
    RENAMED_DESCRIPTION,
    "--program",
    RENAMED_PROGRAM,
    "--shortname",
    RENAMED_SHORTNAME,
    "--repository",
    RENAMED_REPOSITORY,
    "--publishname",
    RENAMED_PUBLISHNAME,
];

/// @brief Copy filter mirroring the script prune contract: the sandbox copy
///        is a plain tree without `.git` (DES-061), without the generated
///        `target/` build tree and `dist/` distribution directory, and
///        without `temp/` (recursion guard).
const COPY_SKIP: [&str; 4] = [".git", "temp", "target", "dist"];

/// @brief Serial number keeping sandbox names unique per process.
static SANDBOX_COUNTER: AtomicU32 = AtomicU32::new(0);

/// @brief Allocate one sandbox root under `temp/` for a scenario.
/// @param tag Scenario label.
/// @return Path of the fresh sandbox root.
fn sandbox_root(tag: &str) -> PathBuf {
    let root = Path::new(TEMP_ROOT).join(format!(
        "rename-me-{tag}-{}-{}",
        std::process::id(),
        SANDBOX_COUNTER.fetch_add(1, Ordering::Relaxed)
    ));
    if root.exists() {
        fs::remove_dir_all(&root).unwrap();
    }
    fs::create_dir_all(&root).unwrap();
    root
}

/// @brief Remove the sandbox root and the scratch root when left empty.
/// @param root Sandbox root to remove.
fn cleanup(root: &Path) {
    let _ = fs::remove_dir_all(root);
    let _ = fs::remove_dir(TEMP_ROOT);
}

/// @brief Copy the template working tree into the sandbox destination.
/// @details Mirrors every tracked and untracked non-ignored working-tree
///          file while skipping `.git`, the `temp/` scratch root (recursion
///          guard), and the generated `target/` directory; the sandbox copy
///          is a plain tree without `.git`, which the script must support
///          (DES-061).
/// @param source Tree to copy.
/// @param destination Sandbox copy root (inside `temp/`).
/// @return `Ok(())` after the copy.
/// @exception io::Error On any copy failure.
fn copy_tree(source: &Path, destination: &Path) -> io::Result<()> {
    fs::create_dir_all(destination)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        if COPY_SKIP.contains(&entry.file_name().to_string_lossy().as_ref()) {
            continue;
        }
        let from = entry.path();
        let to = destination.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy_tree(&from, &to)?;
        } else {
            fs::copy(&from, &to)?;
        }
    }
    Ok(())
}

/// @brief Execute one rename script invocation with captured streams.
/// @param script_path Absolute path of the script to execute.
/// @param parameters Complete CLI parameter vector.
/// @return Completed process with captured stdout and stderr.
fn run_rename_script(script_path: &Path, parameters: &[&str]) -> Output {
    Command::new("bash")
        .arg(script_path)
        .args(parameters)
        .current_dir(REPO_ROOT)
        .output()
        .expect("spawn the rename script")
}

/// @brief Report whether raw file bytes are scannable text.
/// @details Applies the same binary exclusion contract as the script's
///          `grep -I` filter (TST-034): a NUL byte in the leading 8 KiB or
///          a failing strict UTF-8 decode classifies the payload as binary.
/// @param content Raw file bytes.
/// @return `true` when the payload is scannable text.
fn is_text_content(content: &[u8]) -> bool {
    if content[..content.len().min(8192)].contains(&0) {
        return false;
    }
    std::str::from_utf8(content).is_ok()
}

/// @brief Assert the TST-034 residual-free contract over the copy.
/// @details Walks the whole sandbox tree: every file and directory name
///          must avoid all given source strings, and every text-file
///          content (binary archives excluded per TST-034) must avoid them
///          byte-wise; violations panic with the offending path and string.
/// @param copy_root Sandbox copy root to scan.
/// @param sources Source strings that must be absent.
/// @param content_exclusions Paths whose content scan is skipped while
///        their names stay checked; TST-034 excludes the retained script
///        itself, which legitimately carries the substitution table.
fn assert_no_source_strings(copy_root: &Path, sources: &[&str], content_exclusions: &[PathBuf]) {
    let mut stack = vec![copy_root.to_path_buf()];
    while let Some(directory) = stack.pop() {
        for entry in fs::read_dir(&directory).unwrap().flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            for source in sources {
                assert!(
                    !name.contains(source),
                    "source string {source:?} survives in path: {}",
                    path.display()
                );
            }
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if content_exclusions.iter().any(|excluded| path == *excluded) {
                continue;
            }
            let content = fs::read(&path).unwrap();
            if !is_text_content(&content) {
                continue;
            }
            for source in sources {
                assert!(
                    !content
                        .windows(source.len())
                        .any(|window| window == source.as_bytes()),
                    "source string {source:?} survives in file: {}",
                    path.display()
                );
            }
        }
    }
}

/// @brief TST-033, TST-034, and TST-044 happy path: full seven-parameter rename.
/// @details expected_output = exit status `0`, byte-unchanged retention of
///          the copied script on disk (DES-106; the user removes it
///          manually), one exact stdout evidence line per active source
///          string (DES-105), the final change-request message with the
///          byte-exact removal text (DES-107 to DES-109), the residual-free
///          contract over names and text contents excluding the retained
///          script itself (TST-034), and the new identity instantiated
///          across the renamed module, binary, test, and launcher paths
///          (the launcher instantiates to the program long-name path,
///          DES-066); expected_exception = none.
#[test]
fn test_rename_me_complete_rename_removes_all_source_strings() {
    let work_root = sandbox_root("complete");
    let copy_root = work_root.join("template copy");
    copy_tree(Path::new(REPO_ROOT), &copy_root).unwrap();
    let script = copy_root.join("scripts").join("rename-me.sh");
    let result = run_rename_script(&script, &COMPLETE_RENAME_PARAMETERS);
    assert_eq!(
        result.status.code(),
        Some(0),
        "stdout={}\nstderr={}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(
        script.is_file(),
        "the copied rename script must stay on disk; the user removes it manually (DES-106)"
    );
    let retained_bytes = fs::read(&script).unwrap();
    assert_eq!(
        retained_bytes,
        fs::read(Path::new(SCRIPT_PATH)).unwrap(),
        "the retained rename script must remain byte-unchanged (DES-106, TST-033)"
    );
    let stdout = String::from_utf8_lossy(&result.stdout).into_owned();
    for source in SOURCE_STRINGS {
        let expected_line = expected_evidence_line(source);
        assert_eq!(
            stdout.matches(&expected_line).count(),
            1,
            "exactly one evidence line is expected for source {source:?} (DES-105, TST-044)"
        );
    }
    assert!(
        stdout.contains("template renamed successfully"),
        "the final success message must instruct the manual removal (DES-107, TST-044)"
    );
    assert!(
        stdout.contains("slash command /req-change"),
        "the final message must name the /req-change slash command (DES-108, TST-044)"
    );
    assert!(
        stdout.contains("skill req-change"),
        "the final message must name the req-change skill (DES-108, TST-044)"
    );
    assert!(
        stdout.contains(CHANGE_REQUEST_TEXT),
        "the final message must print the exact change-request text (DES-109, TST-044)"
    );
    assert_no_source_strings(&copy_root, &SOURCE_STRINGS, &[script.clone()]);
    assert!(copy_root
        .join("src")
        .join(RENAMED_PROGRAM)
        .join("mod.rs")
        .is_file());
    assert!(copy_root
        .join("src")
        .join(RENAMED_PROGRAM)
        .join("core.rs")
        .is_file());
    assert!(copy_root
        .join("src")
        .join(RENAMED_SHORTNAME)
        .join("main.rs")
        .is_file());
    assert!(copy_root
        .join("src")
        .join(RENAMED_SHORTNAME)
        .join("core.rs")
        .is_file());
    assert!(copy_root
        .join("src")
        .join("bin")
        .join(format!("{RENAMED_SHORTNAME}.rs"))
        .is_file());
    assert!(copy_root
        .join("scripts")
        .join(format!("{RENAMED_PROGRAM}.sh"))
        .is_file());
    assert!(copy_root
        .join("tests")
        .join(format!("{RENAMED_PROGRAM}.rs"))
        .is_file());
    let manifest = fs::read_to_string(copy_root.join("Cargo.toml")).unwrap();
    assert!(manifest.contains(&format!("name = \"{RENAMED_PROGRAM}\"")));
    assert!(manifest.contains(&format!("name = \"{RENAMED_SHORTNAME}\"")));
    assert!(manifest.contains(&format!(
        "https://github.com/{RENAMED_OWNER}/{RENAMED_REPOSITORY}"
    )));
    assert!(manifest.contains(&format!("authors = [\"{RENAMED_AUTHOR}\"]")));
    assert!(manifest.contains(&format!("description = \"{RENAMED_DESCRIPTION}\"")));
    assert!(!copy_root.join("src").join("githubtemplaterust").exists());
    cleanup(&work_root);
}

/// @brief DES-063 boundary: omitted optional parameters keep their source strings.
/// @details expected_output = exit status `0`, absence of the mandatory
///          source strings across names and text contents, and byte-presence
///          of `Francesco Rolando` and `Ogekuri` inside the copied
///          `Cargo.toml` (omission preserves both source strings);
///          expected_exception = none.
#[test]
fn test_rename_me_optional_parameters_default_preserves_author_and_owner() {
    let work_root = sandbox_root("mandatory-only");
    let copy_root = work_root.join("template copy");
    copy_tree(Path::new(REPO_ROOT), &copy_root).unwrap();
    let script = copy_root.join("scripts").join("rename-me.sh");
    let result = run_rename_script(&script, &MANDATORY_ONLY_PARAMETERS);
    assert_eq!(
        result.status.code(),
        Some(0),
        "stdout={}\nstderr={}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    let mandatory_sources: Vec<&str> = SOURCE_STRINGS
        .iter()
        .copied()
        .filter(|source| !OPTIONAL_SOURCE_STRINGS.contains(source))
        .collect();
    assert_no_source_strings(&copy_root, &mandatory_sources, &[script.clone()]);
    let manifest = fs::read_to_string(copy_root.join("Cargo.toml")).unwrap();
    for source in OPTIONAL_SOURCE_STRINGS {
        assert!(
            manifest.contains(source),
            "omitted optional source string must survive: {source:?}"
        );
    }
    cleanup(&work_root);
}

/// @brief DES-062 error boundary: incomplete usage aborts before every mutation.
/// @details expected_output = invoking the tracked script with only
///          `--description` exits non-zero with a non-empty stderr
///          diagnostic (usage contract) and the tracked script file still
///          exists: parameter validation precedes every mutation, so no
///          script removal and no repository mutation can occur (DES-068,
///          DES-106); expected_exception = none.
#[test]
fn test_rename_me_missing_mandatory_parameter_terminates_non_zero() {
    let result = run_rename_script(
        Path::new(SCRIPT_PATH),
        &["--description", RENAMED_DESCRIPTION],
    );
    assert_ne!(
        result.status.code(),
        Some(0),
        "incomplete usage must terminate non-zero (DES-062)"
    );
    assert!(
        !result.stderr.is_empty(),
        "the failure must carry a stderr diagnostic (DES-062)"
    );
    assert!(
        Path::new(SCRIPT_PATH).is_file(),
        "a usage failure must not remove the script (DES-068)"
    );
}
