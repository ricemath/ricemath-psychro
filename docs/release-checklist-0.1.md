# Release checklist for 0.1.0 (owner steps)

Written by row PSY-5 on 2026-11-28. **Nothing has been published.** No tag, no remote, no GitHub
repository, no crates.io upload, no Zenodo record exists. Decision D8 of the plan: the
owner does the first publish of each name. You need no Rust knowledge for this list: each step
says which page to open or which command to type.

Name (checked on 2026-11-28 with a read-only request, it was free): crate `ricemath-psychro`
on crates.io. The Python package (`ricemath-thermo`, PyPI) is in the repository
ricemath-thermo-python; its release is not part of this list.

## Part A. Decisions that block a real release

The row did not decide these. The default in the repository is shown. Change a default by the
action in the last column.

| # | Open decision | Default now | Action when you decide |
|---|---|---|---|
| 1 | **Python names** (file 24 section 9, point 1; file 25 checkpoint item 5). Never answered. | snake_case in `ricemath.thermo.psychro.si` and `.ip`, PsychroLib names in a shim module | The Python package is in the repository ricemath-thermo-python: decide there. |
| 2 | **The checkpoint after PSY-1 was not held** (file 25). Five items: open three PsychroLib docstrings and the JOSS paper and compare the locators; read three specs (`sat_vap_pres`, `t_wet_bulb_from_hum_ratio`, `calc_from_rel_hum`); decide whether the oracle method is enough for 0.1; accept the loose U tolerances and the target-based numerical bounds. | Not done | Do the five items, or write "accepted without checking" here. All 45 specs and their words were written by an agent session. |
| 3 | **Spec findings F2 to F5, F9** (`docs/psy-2-spec-findings.md`): the specs say a tolerance that the code cannot meet (rounding in the oracle, ill-conditioned states). The tests use the measured bound. | Measured bound used in tests; specs and fixtures unchanged | Either accept, or file a row to change the spec text. |
| 4 | **Findings G1 to G7** (`docs/psy-4-findings.md`): 15 pages without a formula, stale sentence in specs, tolerance units not in the specs, no text for edge-case codes. | Pages render what the specs hold | Accept for 0.1, or file spec rows. |
| 5 | **User-facing solver descriptions** (finding 5 of the Python package review, now in ricemath-thermo-python). | Pages describe temperature accuracy and termination; the gate checks for implementer-facing wording. Specs retain the implementation notes. | Review the Python package separately before its release. |
| 6 | **Zenodo licence field.** Zenodo takes one licence; the software has two (MIT OR Apache-2.0). `.zenodo.json` has no licence field. | Left out | Pick on the Zenodo form, or decide that Zenodo shows MIT. |
| 7 | **Repository and package layout** (decisions D5, D25). The plan names two repositories (`ricemath-psychro-rust`, `ricemath-thermo-python`). This repository holds the Rust crate only; the Python package is in the repository ricemath-thermo-python. | Name `ricemath-psychro-rust` in the URLs | Keep the split. If the repository gets another name, change the URL in `Cargo.toml` (field `repository`) and `CITATION.cff` (field `repository-code`). |
| 8 | **Host and publishing of the site** (D30, D31). The static pages and calculator in `site/` are built, not published. D30 would change the interview answer (GitHub Pages). | Nothing is published | Decide the host. Until then, do not publish `site/`. `README.md` and the crate do not link to the site. |
| 9 | **Brand check** (D34, control C10): trademark search for "ricemath" and the line "not connected with Rice University" before brand spending. | Not done | Do it before the repository and the first names are public. |
| 10 | **Outreach** (D15, D28, D8): contacting the PsychroLib authors, announcements. Not approved yet. | None done | Nothing in the release needs it. A courtesy note to the PsychroLib authors is your call. |

Smaller points the repository leaves to you: the wording rule C12 (never "certified",
"guaranteed", "approved") was kept in README, CHANGELOG and the crate description; pinning
GitHub Actions by commit hash (the workflows use major tags, because the hashes cannot be looked
up offline).

## Part B. Fields the owner fills in

None of these was invented. Each one is left out or marked.

- ORCID, affiliation and e-mail of the author: `CITATION.cff` (`authors`), `.zenodo.json`
  (`creators`: add `affiliation`, `orcid`).
- `date-released` in `CITATION.cff` (the day of the tag), and the date in the heading of
  `CHANGELOG.md` (now "unreleased").
- The repository URL (`Cargo.toml`, `CITATION.cff`): now the name from the plan,
  `https://github.com/ricemath/ricemath-psychro-rust`.
- The DOI of the software: Zenodo gives it after the first release; then add it to
  `CITATION.cff` (`doi:`) and the README.
- Zenodo licence (decision 6 above).

## Part C. Steps in order

Do each step once. `[ ]` is for you to tick.

### 1. Check the repository you will publish

- [ ] On the machine with the repository, run `nice -n 10 tools/gate.sh`. The last line must be
  `GATE GREEN`.
- [ ] Run `cargo package` in the repository folder. It builds the crate file and compiles it again
  from that file; it must end with a line that starts with `Packaged`. It sends nothing. (The row
  also ran `cargo publish --dry-run`; result in `docs/pilot-cost-record.md`, section "Dry run".)
- [ ] `Cargo.toml` holds the guard line `publish = false`. Leave it in until step 5. With the guard
  on, `cargo publish` and `cargo publish --dry-run` stop with "cannot be published".

### 2. Reserve the names (D8: you approve each first post)

- [ ] Brand check first (decision 9).
- [ ] crates.io: log in with GitHub at https://crates.io, turn on two-factor authentication
  (Account Settings). The crate name is taken by the first publish (step 8).

### 3. Create the GitHub organisation and the repository

- [ ] Organisation `ricemath` (https://github.com/organizations/plan), two-factor required, team
  `publishers`.
- [ ] Empty repository for the code (name: decision 7). No README, no licence from the form.
- [ ] In the folder of the repository: `git remote add origin <URL of the new repository>`.
  Then `git push origin main` and the branches you want to keep. (This row did not do this.)

### 4. Create the protected environment

In the repository on GitHub: Settings, Environments, New environment.

- [ ] `crates-io`: tick "Required reviewers" and add yourself. Under "Deployment branches and
  tags" choose "Selected" and add the tag pattern `v*`.

The release workflow (`.github/workflows/release.yml`) stops at this job until you
press "Approve".

### 5. First publish of the crate (by hand: crates.io needs the name to exist first)

crates.io trusted publishing can be set up only for a crate that already exists, so the first
version of each name is yours, from your own machine, with your own login (this is D8).

- [ ] https://crates.io/settings/tokens: make a token with scope "publish-new" for this one
  action, copy it. Do not write it in any file.
- [ ] Remove the guard line `publish = false` (and its three comment lines) from `Cargo.toml`, run
  `nice -n 10 tools/gate.sh` again, and commit. This commit will carry the tag. The release
  workflow runs `cargo publish --dry-run`, which needs the guard off.
- [ ] `cargo login` and paste the token. Then, in the repository, on that commit: `cargo publish`.
- [ ] Delete the token on the same page afterwards.
- [ ] Check https://crates.io/crates/ricemath-psychro and https://docs.rs/ricemath-psychro
  (docs.rs builds by itself, in a few minutes).

The first version of the crate is therefore published by you (D8). The release workflow checks
whether the version is already on crates.io and, if so, skips its own publish step.

### 6. Set up trusted publishing

- [ ] crates.io: open https://crates.io/crates/ricemath-psychro/settings, "Trusted Publishing",
  add: owner `ricemath`, repository (name of step 3), workflow file `release.yml`, environment
  `crates-io`.

No token is needed in GitHub. The workflow asks GitHub for a short-lived proof
of identity.

### 7. Decide the open points

- [ ] Part A, decisions 1 to 9. Write the answers in `docs/pilot-cost-record.md` or in the
  decision file of the plan.
- [ ] Fill the fields of Part B.

### 8. The version tag

The version is `0.1.0` in `Cargo.toml`
(`python3 -I tools/check_release_files.py` shows that it agrees with `CHANGELOG.md`,
`CITATION.cff` and `.zenodo.json`).

The crate 0.1.0 is already on crates.io from step 5. The job `publish-crate` sees that and skips
its publish step (the log says "already on crates.io: nothing to publish"). From 0.1.1 on, that
job publishes the crate by trusted publishing, with your approval.

Then:

- [ ] `git tag v0.1.0` and `git push origin v0.1.0`. The workflow starts.

### 9. Approve and verify

- [ ] On your machine, `nice -n 10 tools/gate.sh` ends with `GATE GREEN` (the job `check` on
  GitHub does not run the gate; it runs the Rust tests, the tag check and `cargo package`).
- [ ] Job `publish-crate` waits: press "Review deployments", tick `crates-io`, "Approve and
  deploy".
- [ ] Verify the crate: in an empty folder, `cargo new try && cd try && cargo add ricemath-psychro
  && cargo build`.
- [ ] Create the GitHub release page from the tag. Paste the `CHANGELOG.md` entry, and the
  limits ("Known limits"). Put the date in `CHANGELOG.md` and `CITATION.cff` in a new commit.
- [ ] Zenodo: log in at https://zenodo.org with GitHub, open "GitHub" in the account menu, switch
  on the repository. It makes a record from the release of the page above and reads
  `.zenodo.json` and `CITATION.cff`. Then add the DOI to the README.
- [ ] Do not publish `site/` or announce the release until decisions 8 and 10 are answered.

## What the release job does, in words

`check`: the Rust tests run; the tag must be `v` plus the version in `Cargo.toml`; `cargo package`
runs. It does not run `tools/gate.sh`. `publish-crate`: waits for you; asks crates.io for a
short-lived token through OpenID Connect (trusted publishing, no stored token); runs
`cargo publish` only if this version is not yet on crates.io. The Python package is in the repository ricemath-thermo-python.

Citations: every statement cites a public source (PsychroLib, JOSS 2019, Hyland and Wexler 1983); paid and print works are see-also only (owner decision 2026-12-04).

See also: ASHRAE Handbook, Fundamentals (2017), ch. 1. Further reading only.

## crates.io package

Gate step output (tools/gate.sh, crate package list):

```text
crate package list: 213 files, archive 560385 bytes
```
