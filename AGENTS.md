# gpui-pocket-ui

Components for GPUI apps on a phone, shared by several apps. Made from the components of
`itsbalamurali/gpui-mobile`; see `NOTICE`. The system layer is `c-noblet/gpui-pocket`, which
never depends on this crate.

## Constraints

- Every fix goes straight to `main`, one commit per fix. No branch per app.
- Never rebase or force-push `main`: the apps' lock files point at its commits.
- Nothing here names or special-cases one app.
- `gpui` stays at the version gpui-pocket uses.
- The element that shows a native view, and everything that talks to the system, belongs to gpui-pocket.
- Android's Back is the key `back`, never `escape`.
- A file taken from the Origin Project and changed carries a modification notice (Apache-2.0, section 4b). New notices read `Modified by gpui-pocket-ui (c-noblet/gpui-pocket-ui).` in the file's comment syntax; a file that already has a notice keeps it.
- Every Component is labelled in the README table. It becomes Ready only once proven on a phone.
- Nothing is published on crates.io: every crate has `publish = false`.
- The repository is public: nothing private, no key and no key location.

## Working on gpui-pocket at the same time

An uncommitted, git-ignored `.cargo/config.toml` points cargo at a local checkout:

```toml
[patch."https://github.com/c-noblet/gpui-pocket"]
gpui-pocket = { path = "/path/to/gpui-pocket" }
```

## Agent skills

### Issue tracker

Specs and tickets are local markdown under `.scratch/`, committed and public. See `docs/agents/issue-tracker.md`.

### Triage labels

The five default labels. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: `GLOSSARY.md` at the root. Decisions about the two projects are the ADRs in gpui-pocket. See `docs/agents/domain.md`.
