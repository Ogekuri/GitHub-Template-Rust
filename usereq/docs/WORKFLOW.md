# githubtemplaterust Runtime Workflow

Runtime model derived from static analysis of `src/` only. Declaration file
paths only; no line numbers. Process IDs are stable.

## Execution Units Index

| ID | Type | Parent process | Role | Entrypoint symbol(s) | Defining file(s) |
| --- | --- | --- | --- | --- | --- |
| `PROC:main` | process | none (user shell or `scripts/githubtemplaterust.sh`) | CLI application process: gated version check followed by management-command and configuration-CLI dispatch | `main` (binary `githubtemplaterust`), `main` (binary `templaterust`), both calling `run` | `src/main.rs`, `src/bin/templaterust.rs`, `src/lib.rs`, `src/githubtemplaterust/core.rs`, `src/githubtemplaterust/management.rs`, `src/githubtemplaterust/version_check.rs`, `src/githubtemplaterust/colors.rs`, `src/githubtemplaterust/config.rs`, `src/githubtemplaterust/config_render.rs` |
| `PROC:cargo-manage` | process | `PROC:main` | Transient external `cargo` child process executing the crates.io upgrade, the develop upgrade, or the uninstall (Linux only) | cargo CLI argv from `UPGRADE_COMMAND`, `UPGRADE_FORCE_COMMAND`, `UPGRADE_DEVELOP_COMMAND`, `UPGRADE_DEVELOP_FORCE_COMMAND`, or `UNINSTALL_COMMAND` | `src/githubtemplaterust/management.rs`, `src/githubtemplaterust/core.rs` |

Threads: `PROC:main` — no explicit threads detected. `PROC:cargo-manage` —
external toolchain process, no threads declared under `src/`.

## Execution Units

### PROC:main

- Entrypoint(s): `main` of the `githubtemplaterust` binary
  (`src/main.rs`) and `main` of the `templaterust` binary
  (`src/bin/templaterust.rs`); both execute
  `std::process::exit(githubtemplaterust::core::run())`, so the two
  deployed binaries share one dispatch (`run`, `dispatch`).
- Lifecycle/trigger: starts on CLI invocation; reads the process
  arguments, locks stdout and stderr, binds the production
  `SystemRuntime`, and runs `dispatch`: the gated online version check
  executes before argument parsing unless the configuration switch
  `version_check:disable-version-check` equals `yes` (`--ver` and
  `--version` run the dual-source report instead, independent of the
  switch and of the gate); then the help screen, the version report,
  `--upgrade` with the `--dev`/`--develop` and `--force` modifiers,
  `--uninstall`, or one of the configuration commands is handled; the
  process terminates with the dispatch exit code. An I/O failure of a
  writer prints `Error: <cause>` on stderr and yields exit code `1`.
- Internal Call-Trace Tree (internal functions only, call order):
  - `run(...)`: process entry, argument collection, stream binding, exit-code mapping [`src/githubtemplaterust/core.rs`]
    - `SystemRuntime::new(...)`: builds the production runtime with the `User-Agent` identity [`src/githubtemplaterust/core.rs`]
      - `HttpTransport::new(...)`: blocking HTTPS transport with the hardcoded 2 s global timeout [`src/githubtemplaterust/version_check.rs`]
    - `dispatch(args, runtime, out, err)`: gated check, then command routing [`src/githubtemplaterust/core.rs`]
      - external boundaries: process arguments, stdout and stderr locks
      - `SystemRuntime::home_dir(...)`: `$HOME` lookup with account-home fallback [`src/githubtemplaterust/core.rs`]
      - `config::config_path(home)`: `$HOME/.config/githubtemplaterust/config.json` [`src/githubtemplaterust/config.rs`]
      - `config::version_check_disabled(path)`: tolerant switch reader; absent, unreadable, malformed, or non-object files keep the check enabled [`src/githubtemplaterust/config.rs`]
        - `config::load_display(path)`: schema-shaped projection of the stored payload [`src/githubtemplaterust/config.rs`]
          - `config::read_payload(path)`: read and parse the configuration JSON document [`src/githubtemplaterust/config.rs`]
          - `config::json_type_name(value)`: diagnostic type name for a non-object root [`src/githubtemplaterust/config.rs`]
      - `RuntimeTransport::new(runtime)`: captures the cache path and the check epoch [`src/githubtemplaterust/core.rs`]
        - `SystemRuntime::home_dir(...)` [`src/githubtemplaterust/core.rs`]
        - `version_check::cache_path(home)`: `$HOME/.cache/githubtemplaterust/check_version_idle-time.json` [`src/githubtemplaterust/version_check.rs`]
        - `SystemRuntime::now_epoch(...)`: wall-clock read [`src/githubtemplaterust/core.rs`]
          - `version_check::now_epoch()`: epoch seconds [`src/githubtemplaterust/version_check.rs`]
      - `check_environment(transport)`: binds the `CheckEnv` of one check execution [`src/githubtemplaterust/core.rs`]
      - `version_check::run_version_check(env, VERSION, false, out)`: gated availability check (REQ-007 to REQ-015) [`src/githubtemplaterust/version_check.rs`]
        - `colors::notification_colors()`: hardcoded ANSI prefixes [`src/githubtemplaterust/colors.rs`]
          - `colors::color_config()`: parses the embedded JSON document once [`src/githubtemplaterust/colors.rs`]
          - `colors::palette()`: ordered palette of the embedded document [`src/githubtemplaterust/colors.rs`]
        - `version_check::read_cache(path)`: idle-time cache read, cache miss on any error [`src/githubtemplaterust/version_check.rs`]
        - `version_check::gate_allows_request(cache, now)`: idle-time gate [`src/githubtemplaterust/version_check.rs`]
        - `CheckEnv::fetch_latest(FetchTarget::CratesIo)`: HTTPS query plus crates.io extraction [`src/githubtemplaterust/version_check.rs`]
          - `RuntimeTransport::fetch(target)`: adapter over the runtime [`src/githubtemplaterust/core.rs`]
            - `SystemRuntime::fetch(target)` [`src/githubtemplaterust/core.rs`]
              - `HttpTransport::fetch(target)`: blocking GET with `User-Agent` and `Accept` headers [`src/githubtemplaterust/version_check.rs`]
                - `classify_error(error)`: status, timeout, or transport classification [`src/githubtemplaterust/version_check.rs`]
          - `version_check::extract_crates_version(body)`: `crate.max_stable_version`, fallback `crate.max_version` [`src/githubtemplaterust/version_check.rs`]
        - `report_failure(env, error, out)`: red failure note plus 86400 s backoff [`src/githubtemplaterust/version_check.rs`]
          - `version_check::print_colored(out, color, message)`: ANSI-colored stdout line [`src/githubtemplaterust/version_check.rs`]
          - `version_check::persist_cache(path, epoch, delay)`: best-effort cache write [`src/githubtemplaterust/version_check.rs`]
        - `version_check::parse_version(latest)`: tolerant tuple key [`src/githubtemplaterust/version_check.rs`]
        - `version_check::parse_version(installed)`: tolerant tuple key [`src/githubtemplaterust/version_check.rs`]
        - `version_check::print_colored(out, new_version_color, message)`: green availability note when the latest version is greater [`src/githubtemplaterust/version_check.rs`]
        - `version_check::persist_cache(path, epoch, 3600)`: success refresh [`src/githubtemplaterust/version_check.rs`]
          - `version_check::write_cache(path, epoch, delay)`: four-field cache document [`src/githubtemplaterust/version_check.rs`]
            - `version_check::cache_payload(epoch, delay)`: builds the ordered four-field object [`src/githubtemplaterust/version_check.rs`]
              - `version_check::human_timestamp(epoch)`: UTC ISO-8601 rendering of the check instant [`src/githubtemplaterust/version_check.rs`]
                - `version_check::civil_from_days(days)`: civil-date conversion [`src/githubtemplaterust/version_check.rs`]
              - `version_check::human_timestamp(idle_epoch)`: UTC ISO-8601 rendering of the idle instant [`src/githubtemplaterust/version_check.rs`]
                - `version_check::civil_from_days(days)` [`src/githubtemplaterust/version_check.rs`]
            - `config::json_document(value)`: compact JSON serialization [`src/githubtemplaterust/config.rs`]
              - `config::write_json(value, text)`: recursive serializer [`src/githubtemplaterust/config.rs`]
      - `management::print_help(VERSION, out)`: help screen for no arguments, `--help`, or unknown input [`src/githubtemplaterust/management.rs`]
        - `management::build_help_text(version)`: REQ-001 template rendering [`src/githubtemplaterust/management.rs`]
          - `management::help_entry(flag, description)`: one aligned entry line, repeated for every listed flag [`src/githubtemplaterust/management.rs`]
      - `version_check::run_version_report(env, VERSION, out)`: dual-source report for `--ver` and `--version` (REQ-002, REQ-027 to REQ-031) [`src/githubtemplaterust/version_check.rs`]
        - `colors::notification_colors()` [`src/githubtemplaterust/colors.rs`]
          - `colors::color_config()` [`src/githubtemplaterust/colors.rs`]
        - `fetch_report_source(env, FetchTarget::CratesIo, error_color, out)`: crates.io row [`src/githubtemplaterust/version_check.rs`]
          - `CheckEnv::fetch_latest(target)` [`src/githubtemplaterust/version_check.rs`]
            - `RuntimeTransport::fetch(target)` [`src/githubtemplaterust/core.rs`]
              - `SystemRuntime::fetch(target)` [`src/githubtemplaterust/core.rs`]
                - `HttpTransport::fetch(target)` [`src/githubtemplaterust/version_check.rs`]
                  - `classify_error(error)` [`src/githubtemplaterust/version_check.rs`]
            - `version_check::extract_crates_version(body)` [`src/githubtemplaterust/version_check.rs`]
          - `version_check::print_colored(out, error_color, message)`: red note naming the failed source [`src/githubtemplaterust/version_check.rs`]
          - `version_check::unknown_value(reason)`: `unknown (<reason>)` placeholder [`src/githubtemplaterust/version_check.rs`]
        - `fetch_report_source(env, FetchTarget::GitHub, error_color, out)`: GitHub row [`src/githubtemplaterust/version_check.rs`]
          - `CheckEnv::fetch_latest(target)` [`src/githubtemplaterust/version_check.rs`]
            - `RuntimeTransport::fetch(target)` [`src/githubtemplaterust/core.rs`]
              - `SystemRuntime::fetch(target)` [`src/githubtemplaterust/core.rs`]
                - `HttpTransport::fetch(target)` [`src/githubtemplaterust/version_check.rs`]
                  - `classify_error(error)` [`src/githubtemplaterust/version_check.rs`]
            - `version_check::extract_github_version(body)`: `tag_name` stripped of its `v` prefix [`src/githubtemplaterust/version_check.rs`]
          - `version_check::print_colored(out, error_color, message)` [`src/githubtemplaterust/version_check.rs`]
          - `version_check::unknown_value(reason)` [`src/githubtemplaterust/version_check.rs`]
        - `version_check::format_report_row(label, value)`: installed row, label padded to 18 characters [`src/githubtemplaterust/version_check.rs`]
        - `version_check::format_report_row(label, value)`: crates.io row [`src/githubtemplaterust/version_check.rs`]
        - `version_check::format_report_row(label, value)`: GitHub row [`src/githubtemplaterust/version_check.rs`]
        - `version_check::persist_cache(path, epoch, delay)`: 3600 s or 86400 s following the crates.io outcome [`src/githubtemplaterust/version_check.rs`]
          - `version_check::write_cache(path, epoch, delay)` [`src/githubtemplaterust/version_check.rs`]
            - `version_check::cache_payload(epoch, delay)` [`src/githubtemplaterust/version_check.rs`]
              - `version_check::human_timestamp(epoch)` [`src/githubtemplaterust/version_check.rs`]
                - `version_check::civil_from_days(days)` [`src/githubtemplaterust/version_check.rs`]
              - `version_check::human_timestamp(idle_epoch)` [`src/githubtemplaterust/version_check.rs`]
                - `version_check::civil_from_days(days)` [`src/githubtemplaterust/version_check.rs`]
            - `config::json_document(value)` [`src/githubtemplaterust/config.rs`]
              - `config::write_json(value, text)` [`src/githubtemplaterust/config.rs`]
      - `management::cmd_upgrade(runtime, develop, force, out, err)`: `--upgrade` variants (REQ-003, REQ-004, REQ-032 to REQ-038) [`src/githubtemplaterust/management.rs`]
        - `management::upgrade_command(develop, force)`: exact argv selection [`src/githubtemplaterust/management.rs`]
        - `management::run_management_command(runtime, "--upgrade", command, out, err)`: platform gate [`src/githubtemplaterust/management.rs`]
          - `SystemRuntime::is_linux()`: compile-time platform token [`src/githubtemplaterust/core.rs`]
            - `management::is_linux()`: `std::env::consts::OS == "linux"` [`src/githubtemplaterust/management.rs`]
          - `management::manual_fallback(flag, command)`: warning plus manual command on non-Linux platforms [`src/githubtemplaterust/management.rs`]
          - `SystemRuntime::run_command(argv)`: child spawn on Linux, exit-code propagation [`src/githubtemplaterust/core.rs`]
      - `management::cmd_uninstall(runtime, out, err)`: `--uninstall` (REQ-005, REQ-006) [`src/githubtemplaterust/management.rs`]
        - `management::run_management_command(runtime, "--uninstall", UNINSTALL_COMMAND, out, err)` [`src/githubtemplaterust/management.rs`]
          - `SystemRuntime::is_linux()` [`src/githubtemplaterust/core.rs`]
            - `management::is_linux()` [`src/githubtemplaterust/management.rs`]
          - `management::manual_fallback(flag, command)` [`src/githubtemplaterust/management.rs`]
          - `SystemRuntime::run_command(argv)` [`src/githubtemplaterust/core.rs`]
      - `config::handle_get(args, config_file, out, err)`: `--get Path` (REQ-016) [`src/githubtemplaterust/config.rs`]
        - `config::operand_values(args, "--get", 1, 1)`: operand extraction with arity check [`src/githubtemplaterust/config.rs`]
          - `config::usage_examples(flag)`: schema-valid examples on arity failure [`src/githubtemplaterust/config.rs`]
            - `config::default_config()`: schema defaults in canonical order [`src/githubtemplaterust/config.rs`]
        - `config::single(operands)`: unwraps the validated operand [`src/githubtemplaterust/config.rs`]
        - `config::ensure_bootstrapped(path)`: creates directories and the empty-object bootstrap file when absent (REQ-052) [`src/githubtemplaterust/config.rs`]
          - `config::atomic_write_json(path, payload)`: bootstrap file initialization [`src/githubtemplaterust/config.rs`]
        - `config::load_strict(path)`: read plus sparse strict validation (REQ-053) [`src/githubtemplaterust/config.rs`]
          - `config::read_payload(path)` [`src/githubtemplaterust/config.rs`]
          - `config::validate_config(payload)`: unknown-key rejection, sparse key acceptance, and enum membership (REQ-053) [`src/githubtemplaterust/config.rs`]
            - `config::section(token)`: schema section lookup [`src/githubtemplaterust/config.rs`]
            - `SectionSpec::param(token)`: schema parameter lookup [`src/githubtemplaterust/config.rs`]
            - `ParamSpec::allows(value)`: enum membership [`src/githubtemplaterust/config.rs`]
            - `ParamSpec::allowed_values()`: diagnostic value list [`src/githubtemplaterust/config.rs`]
            - `config::json_type_name(value)`: diagnostic type name [`src/githubtemplaterust/config.rs`]
            - `sorted(tokens)`: diagnostic ordering [`src/githubtemplaterust/config.rs`]
            - `bracketed(tokens)`: diagnostic list rendering [`src/githubtemplaterust/config.rs`]
            - `unknown_keys_message(prefix, label, unknown)`: unknown-key diagnostic text (REQ-053) [`src/githubtemplaterust/config.rs`]
        - `config::effective_config(payload)`: schema defaults overlaid with the stored overrides (REQ-016, REQ-049) [`src/githubtemplaterust/config.rs`]
          - `config::default_config()`: schema defaults in canonical order [`src/githubtemplaterust/config.rs`]
        - `config::resolve_path(path)`: canonical path resolution (REQ-022) [`src/githubtemplaterust/config.rs`]
          - `config::section(token)` [`src/githubtemplaterust/config.rs`]
          - `SectionSpec::param(token)` [`src/githubtemplaterust/config.rs`]
          - `valid_sections()`: diagnostic section list [`src/githubtemplaterust/config.rs`]
          - `quoted(token)`: diagnostic quoting [`src/githubtemplaterust/config.rs`]
        - `config::get_value(payload, path)`: value at the resolved path [`src/githubtemplaterust/config.rs`]
        - `config::json_document(value)`: one compact JSON document [`src/githubtemplaterust/config.rs`]
          - `config::write_json(value, text)` [`src/githubtemplaterust/config.rs`]
        - `config::fail(error, err)`: stderr diagnostic with exit status 1 on any failure [`src/githubtemplaterust/config.rs`]
      - `config::handle_set(args, config_file, out, err)`: `--set Path Value` (REQ-017) [`src/githubtemplaterust/config.rs`]
        - `config::operand_values(args, "--set", 2, 2)` [`src/githubtemplaterust/config.rs`]
          - `config::usage_examples(flag)` [`src/githubtemplaterust/config.rs`]
            - `config::default_config()` [`src/githubtemplaterust/config.rs`]
        - `config::ensure_bootstrapped(path)` [`src/githubtemplaterust/config.rs`]
          - `config::atomic_write_json(path, payload)` [`src/githubtemplaterust/config.rs`]
        - `config::load_strict(path)` [`src/githubtemplaterust/config.rs`]
          - `config::read_payload(path)` [`src/githubtemplaterust/config.rs`]
          - `config::validate_config(payload)` [`src/githubtemplaterust/config.rs`]
        - `config::set_value(payload, path, raw)`: typed mutation on a copy, pruned of default values (REQ-017, REQ-049, DES-101) [`src/githubtemplaterust/config.rs`]
          - `config::resolve_path(path)` [`src/githubtemplaterust/config.rs`]
          - `config::parse_value(param, raw)`: Selection token validation [`src/githubtemplaterust/config.rs`]
            - `ParamSpec::allows(value)` [`src/githubtemplaterust/config.rs`]
          - `root_mut(payload)`: mutable root object [`src/githubtemplaterust/config.rs`]
          - `config::prune_default_values(payload)`: removes default-valued members and emptied sections (REQ-049 to REQ-051, DES-101) [`src/githubtemplaterust/config.rs`]
            - `config::default_config()`: default values driving the pruning [`src/githubtemplaterust/config.rs`]
          - `config::validate_config(payload)`: sparse key acceptance and enum membership (REQ-053) [`src/githubtemplaterust/config.rs`]
        - `config::atomic_write_json(path, updated)`: atomic persistence (DES-014) [`src/githubtemplaterust/config.rs`]
          - `read_prior_mode(path)`: permission bits of the prior file [`src/githubtemplaterust/config.rs`]
          - `open_temporary(path)`: exclusive same-directory temporary file [`src/githubtemplaterust/config.rs`]
          - `commit_temporary(temporary, temporary_path, target, text, prior_mode)`: write, fsync, rename [`src/githubtemplaterust/config.rs`]
            - `apply_prior_mode(temporary_path, mode)`: mode preservation [`src/githubtemplaterust/config.rs`]
        - `config::fail(error, err)` [`src/githubtemplaterust/config.rs`]
      - `config::handle_unset(args, config_file, out, err)`: `--unset Path` (REQ-018) [`src/githubtemplaterust/config.rs`]
        - `config::operand_values(args, "--unset", 1, 1)` [`src/githubtemplaterust/config.rs`]
          - `config::usage_examples(flag)` [`src/githubtemplaterust/config.rs`]
            - `config::default_config()` [`src/githubtemplaterust/config.rs`]
        - `config::single(operands)` [`src/githubtemplaterust/config.rs`]
        - `config::ensure_bootstrapped(path)` [`src/githubtemplaterust/config.rs`]
          - `config::atomic_write_json(path, payload)` [`src/githubtemplaterust/config.rs`]
        - `config::load_strict(path)` [`src/githubtemplaterust/config.rs`]
          - `config::read_payload(path)` [`src/githubtemplaterust/config.rs`]
          - `config::validate_config(payload)` [`src/githubtemplaterust/config.rs`]
        - `config::unset_value(payload, path)`: restore-to-default removal mutation on a copy (REQ-018, REQ-049, DES-101) [`src/githubtemplaterust/config.rs`]
          - `config::resolve_path(path)` [`src/githubtemplaterust/config.rs`]
          - `root_mut(payload)` [`src/githubtemplaterust/config.rs`]
          - `config::prune_default_values(payload)`: removes default-valued members and emptied sections (REQ-049 to REQ-051, DES-101) [`src/githubtemplaterust/config.rs`]
            - `config::default_config()`: default values driving the pruning [`src/githubtemplaterust/config.rs`]
          - `config::validate_config(payload)`: sparse key acceptance and enum membership (REQ-053) [`src/githubtemplaterust/config.rs`]
        - `config::atomic_write_json(path, updated)` [`src/githubtemplaterust/config.rs`]
          - `read_prior_mode(path)` [`src/githubtemplaterust/config.rs`]
          - `open_temporary(path)` [`src/githubtemplaterust/config.rs`]
          - `commit_temporary(...)` [`src/githubtemplaterust/config.rs`]
            - `apply_prior_mode(temporary_path, mode)` [`src/githubtemplaterust/config.rs`]
        - `config::fail(error, err)` [`src/githubtemplaterust/config.rs`]
      - `config::handle_print_raw(args, config_file, out, err)`: `--print-raw` (REQ-021) [`src/githubtemplaterust/config.rs`]
        - `config::operand_values(args, "--print-raw", 0, 0)` [`src/githubtemplaterust/config.rs`]
          - `config::usage_examples(flag)` [`src/githubtemplaterust/config.rs`]
            - `config::default_config()` [`src/githubtemplaterust/config.rs`]
        - `config::ensure_bootstrapped(path)` [`src/githubtemplaterust/config.rs`]
          - `config::atomic_write_json(path, payload)` [`src/githubtemplaterust/config.rs`]
        - `config::fail(error, err)` [`src/githubtemplaterust/config.rs`]
      - `config_render::handle_print(args, config_file, out, err)`: `--print [Path]` (REQ-019) [`src/githubtemplaterust/config_render.rs`]
        - `render_tree_command(args, "--print", config_file, build_print_root)`: load, build, and render [`src/githubtemplaterust/config_render.rs`]
          - `config::operand_values(args, "--print", 0, 1)` [`src/githubtemplaterust/config.rs`]
            - `config::usage_examples(flag)` [`src/githubtemplaterust/config.rs`]
              - `config::default_config()` [`src/githubtemplaterust/config.rs`]
          - `config::ensure_bootstrapped(path)` [`src/githubtemplaterust/config.rs`]
            - `config::atomic_write_json(path, payload)` [`src/githubtemplaterust/config.rs`]
          - `config::load_display(path)`: stale-schema tolerant projection [`src/githubtemplaterust/config.rs`]
            - `config::read_payload(path)` [`src/githubtemplaterust/config.rs`]
            - `config::json_type_name(value)` [`src/githubtemplaterust/config.rs`]
          - `build_print_root(payload, path)`: display root of the current values [`src/githubtemplaterust/config_render.rs`]
            - `config::resolve_path(path)`: only when a path operand is present [`src/githubtemplaterust/config.rs`]
            - `build_print_section(section, payload)`: section node with parameter children [`src/githubtemplaterust/config_render.rs`]
              - `current_value(payload, section_token, param)`: stored value or schema default [`src/githubtemplaterust/config_render.rs`]
              - `build_print_parameter(section, param, value)`: parameter node with the `Sel` and `Value` table [`src/githubtemplaterust/config_render.rs`]
                - `json_string(text)`: JSON string literal rendering [`src/githubtemplaterust/config_render.rs`]
                - `format_table(headers, rows)`: measured-width box-drawing table [`src/githubtemplaterust/config_render.rs`]
                  - `display_width(text)`: terminal-cell width [`src/githubtemplaterust/config_render.rs`]
                - `selection_rows(param, current)`: exactly one `[*]` row [`src/githubtemplaterust/config_render.rs`]
                  - `json_string(token)` [`src/githubtemplaterust/config_render.rs`]
              - `section_heading(section)`: `[Path: <canonical path>]` heading [`src/githubtemplaterust/config_render.rs`]
          - `render_tree(root)`: canonical prefix traversal [`src/githubtemplaterust/config_render.rs`]
            - `emit_node(node, ancestor_has_next, is_last, lines)`: recursive node, details, and children emission [`src/githubtemplaterust/config_render.rs`]
        - `config::fail(error, err)` [`src/githubtemplaterust/config.rs`]
      - `config_render::handle_info(args, config_file, out, err)`: `--info [Path]` (REQ-020) [`src/githubtemplaterust/config_render.rs`]
        - `render_tree_command(args, "--info", config_file, build_info_root)`: load, build, and render [`src/githubtemplaterust/config_render.rs`]
          - `config::operand_values(args, "--info", 0, 1)` [`src/githubtemplaterust/config.rs`]
            - `config::usage_examples(flag)` [`src/githubtemplaterust/config.rs`]
              - `config::default_config()` [`src/githubtemplaterust/config.rs`]
          - `config::ensure_bootstrapped(path)` [`src/githubtemplaterust/config.rs`]
            - `config::atomic_write_json(path, payload)` [`src/githubtemplaterust/config.rs`]
          - `config::load_display(path)` [`src/githubtemplaterust/config.rs`]
            - `config::read_payload(path)` [`src/githubtemplaterust/config.rs`]
            - `config::json_type_name(value)` [`src/githubtemplaterust/config.rs`]
          - `build_info_root(path)`: display root of the schema documentation [`src/githubtemplaterust/config_render.rs`]
            - `config::resolve_path(path)`: only when a path operand is present [`src/githubtemplaterust/config.rs`]
            - `build_info_section(section)`: section node with overwrite and reset commands [`src/githubtemplaterust/config_render.rs`]
              - `config::default_config()`: schema-valid sample object [`src/githubtemplaterust/config.rs`]
              - `build_info_parameter(section, param)`: parameter node with type, constraints, default, and `Allowed Values` table [`src/githubtemplaterust/config_render.rs`]
                - `ParamSpec::constraints()`: allowed-value count [`src/githubtemplaterust/config.rs`]
                - `color_meaning(token)`: ANSI SGR meaning for palette tokens [`src/githubtemplaterust/config_render.rs`]
                  - `colors::palette()` [`src/githubtemplaterust/colors.rs`]
                    - `colors::color_config()` [`src/githubtemplaterust/colors.rs`]
                - `json_string(text)` [`src/githubtemplaterust/config_render.rs`]
                - `format_table(headers, rows)` [`src/githubtemplaterust/config_render.rs`]
                  - `display_width(text)` [`src/githubtemplaterust/config_render.rs`]
              - `section_heading(section)` [`src/githubtemplaterust/config_render.rs`]
            - `build_info_parameter(section, param)`: only when the path names a parameter [`src/githubtemplaterust/config_render.rs`]
          - `render_tree(root)` [`src/githubtemplaterust/config_render.rs`]
            - `emit_node(node, ancestor_has_next, is_last, lines)` [`src/githubtemplaterust/config_render.rs`]
        - `config::fail(error, err)` [`src/githubtemplaterust/config.rs`]
  - Not reachable from the process entrypoints: the skeleton copy module
    `templaterust::main` (scaffold dispatcher placeholder returning `0`)
    is compiled into the library crate and is callable only by library
    consumers [`src/lib.rs`, `src/templaterust/main.rs`, `src/templaterust/core.rs`].
- External Boundaries: process arguments and `$HOME` environment variable
  (`std::env`), wall clock (`std::time::SystemTime`), compile-time platform
  token (`std::env::consts::OS`), stdout and stderr writers, cache and
  configuration files under `$HOME`, HTTPS client (`ureq`, rustls
  transport, Mozilla root store), child-process spawn
  (`std::process::Command`), process exit (`std::process::exit`).

### PROC:cargo-manage

- Entrypoint(s): external `cargo` executable addressed through
  `SystemRuntime::run_command`; argv `cargo install githubtemplaterust`
  (REQ-003), argv `cargo install githubtemplaterust --force` (REQ-035),
  argv `cargo install --git https://github.com/Ogekuri/GitHub-Template-Rust
  --branch develop` (REQ-032, selected by `--dev` or `--develop`, REQ-034),
  argv `cargo install --force --git
  https://github.com/Ogekuri/GitHub-Template-Rust --branch develop`
  (REQ-036), or argv `cargo uninstall githubtemplaterust` (REQ-005).
- Lifecycle/trigger: spawned by `PROC:main` only when `is_linux()` is true
  and the user passed `--upgrade` or `--uninstall`; standard streams are
  inherited; the process runs to completion and its exit code propagates
  to `PROC:main` as the CLI exit code (a signal-terminated child yields
  `1`; an unspawnable executable yields a stderr diagnostic and `1`).
- Internal Call-Trace Tree: none under `src/` (external toolchain process;
  the argv constants are declared in `src/githubtemplaterust/management.rs`
  and the spawn is performed by `SystemRuntime::run_command` in
  `src/githubtemplaterust/core.rs`).
- External Boundaries: `cargo` executable lookup on `PATH`, crates.io and
  git registries accessed by cargo, inherited stdio.

## Communication Edges

| # | Direction | Mechanism | Endpoint / Channel | Payload / Data shape | Declaration file path(s) |
| --- | --- | --- | --- | --- | --- |
| 1 | `PROC:main` (binary entries) -> `PROC:main` (dispatch) | direct function call through `std::process::exit` | `githubtemplaterust::core::run` | no arguments; the dispatch exit code becomes the process exit status | `src/main.rs`, `src/bin/templaterust.rs`, `src/lib.rs`, `src/githubtemplaterust/core.rs` |
| 2 | `PROC:main` -> process environment | `std::env::args_os`, `std::env::var_os("HOME")`, `std::env::home_dir` | process arguments and environment | CLI argument vector; `$HOME` path deriving the cache and configuration paths (CTN-008) | `src/githubtemplaterust/core.rs` |
| 3 | `PROC:main` -> OS clock | `std::time::SystemTime::now` | system clock | epoch seconds captured once per check (REQ-010) | `src/githubtemplaterust/core.rs`, `src/githubtemplaterust/version_check.rs` |
| 4 | `PROC:main` -> filesystem (cache) | JSON file read; best-effort write with parent-directory creation | `$HOME/.cache/githubtemplaterust/check_version_idle-time.json` | four-field JSON document: `last_check_epoch`, `last_check_human`, `idle_time_epoch`, `idle_time_human` (REQ-010, REQ-011, REQ-046) | `src/githubtemplaterust/version_check.rs`, `src/githubtemplaterust/config.rs` |
| 5 | `PROC:main` -> crates.io (network) | HTTPS GET through the blocking `ureq` client, 2 s global timeout, `User-Agent` and `Accept: application/json` headers | `https://crates.io/api/v1/crates/githubtemplaterust` | JSON object; version read from `crate.max_stable_version` with fallback to `crate.max_version` (REQ-009, REQ-028) | `src/githubtemplaterust/version_check.rs`, `src/githubtemplaterust/core.rs` |
| 6 | `PROC:main` -> GitHub API (network) | HTTPS GET through the blocking `ureq` client, 2 s global timeout, `User-Agent` and `Accept: application/vnd.github+json` headers | `https://api.github.com/repos/Ogekuri/GitHub-Template-Rust/releases/latest` | JSON object with `tag_name`, stripped of its `v` prefix (REQ-029) | `src/githubtemplaterust/version_check.rs`, `src/githubtemplaterust/core.rs` |
| 7 | `PROC:main` -> filesystem (configuration) | JSON file read (strict and tolerant loaders); atomic write through an exclusive same-directory temporary file, fsync, mode preservation, and rename; raw byte read | `$HOME/.config/githubtemplaterust/config.json` | sparse schema JSON object holding only the non-default overrides of the `version_check` section with the `disable-version-check` Selection (REQ-042, REQ-049 to REQ-051); an all-default configuration and the bootstrap file persist as `{}` (REQ-051, REQ-052); two-space indentation and trailing newline after `--set` or `--unset`; exact bytes for `--print-raw` (DES-014, REQ-021) | `src/githubtemplaterust/config.rs`, `src/githubtemplaterust/config_render.rs`, `src/githubtemplaterust/core.rs` |
| 8 | `PROC:main` -> stdout | locked `std::io::Stdout` writer, optionally with ANSI SGR prefixes (bright green 92, bright red 91) and reset | console stdout | help screen (REQ-001); three-row aligned version report (REQ-027); availability and failure notifications (REQ-012, REQ-014); non-Linux warning plus manual command (REQ-004, REQ-006); one compact JSON document for `--get` (REQ-016); box-drawing trees for `--print` and `--info` (REQ-019, REQ-020); raw file bytes for `--print-raw` (REQ-021) | `src/githubtemplaterust/core.rs`, `src/githubtemplaterust/management.rs`, `src/githubtemplaterust/version_check.rs`, `src/githubtemplaterust/colors.rs`, `src/githubtemplaterust/config.rs`, `src/githubtemplaterust/config_render.rs` |
| 9 | `PROC:main` -> stderr | locked `std::io::Stderr` writer | console stderr | `Error: <diagnostic>` configuration diagnostics with exit status 1 (REQ-023); spawn failure diagnostic; writer failure diagnostic | `src/githubtemplaterust/core.rs`, `src/githubtemplaterust/management.rs`, `src/githubtemplaterust/config.rs`, `src/githubtemplaterust/config_render.rs` |
| 10 | `PROC:main` -> `PROC:cargo-manage` | child-process spawn through `std::process::Command::status`, standard streams inherited | `cargo` executable resolved on `PATH` | argv `UPGRADE_COMMAND`, `UPGRADE_FORCE_COMMAND`, `UPGRADE_DEVELOP_COMMAND`, `UPGRADE_DEVELOP_FORCE_COMMAND`, or `UNINSTALL_COMMAND`; child exit code returned to `PROC:main` (REQ-003, REQ-005, REQ-032, REQ-034, REQ-035, REQ-036) | `src/githubtemplaterust/management.rs`, `src/githubtemplaterust/core.rs` |
| 11 | `PROC:main` -> process termination | `std::process::exit` | operating system process exit | dispatch exit code (`0`, child exit code, or `1`) | `src/main.rs`, `src/bin/templaterust.rs`, `src/githubtemplaterust/core.rs` |
