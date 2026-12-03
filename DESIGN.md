# Marmota design document

**Status:** Draft for maintainer review  
**Scope:** Product principles, template semantics, runtime guarantees and architectural direction  
**Baseline:** Marmota 2.0.2, [`a4b24cd`](https://github.com/B3ella/marmota/commit/a4b24cdd0c2cb46b7f722ea5480a709c27bad117)

This document describes the intended design, not a claim that every guarantee is already implemented. It should evolve when an explicit design decision changes. Implementation order belongs in the roadmap and milestones.

## 1. Purpose and scope

Marmota is an editor-independent templating engine for dynamic Markdown daily notes. It combines a template with an evaluation date, configuration and historical notes to produce a document that supports a user's daily routine.

The generated document is the primary interface between the program and its user. A user should be able to read, edit and retain their notes without Marmota or a particular editor.

Marmota is not a note editor, task manager, calendar or general-purpose programming language. Additional capabilities are valuable when they improve what a template can express. A broad Markdown processor, dynamic plugin framework, database and general-purpose language runtime are not current goals.

## 2. Design principles

| Principle | Consequence |
| --- | --- |
| Reliability first | A useful, imperfect daily note is preferable to no note. |
| The document is the interface | Errors that matter to the user must be visible in the generated Markdown, not solely in logs. |
| No silent failure | If an operation fails and a fallback is used, explain the failure and the fallback. |
| User control | Preserve existing user files during ordinary generation; replacement must be intentional. |
| Determinism | Identical evaluation inputs should produce identical rendered content. |
| Templating first | Interpret only structures and functionality that matter to template expressions. |
| Editor independence | Keep template semantics independent of the CLI, Obsidian and operating-system conveniences. |
| Simplicity | Introduce abstractions when concrete requirements justify them. |

## 3. Template language

### 3.1 Current language

The current implementation supports `!copy_last_day`, `!copy_tasks`, `!by_weekday(...)` and `!on_date(...)`, alongside literal text. The weekday order is Sunday through Saturday. `!on_date` uses a day/month condition, not a year-specific date.

Preserve the intended behavior of existing valid templates during refactoring. Corrections to documented bugs and deliberate semantic changes should be identified, tested and documented rather than concealed as internal refactors.

### 3.2 Markdown awareness

Markdown is literal by default. Recognize a Markdown structure only when it affects the behavior of a supported expression. Headings matter because carryover expressions use sections; checkbox syntax matters because task carryover filters completed tasks.

Do not implement a full Markdown AST or interpret fenced code, tables, links or other constructs merely for completeness. If recognizing a construct is necessary to correctly implement a token (for example, avoiding a false section heading in a code fence), its recognition is justified by that token's semantics. Otherwise preserve the text.

Duplicate heading resolution, supported heading forms, and checkbox variants such as indentation or uppercase `X` need explicit decisions and tests as the relevant tokens evolve.

### 3.3 Escaping

A backslash immediately before a recognized template expression prevents its evaluation. The escape is consumed by the template language and the expression is emitted literally.

```text
\!copy_tasks
```

Expected rendered text:

```text
!copy_tasks
```

Preserve unrelated backslashes and ordinary Markdown. Exact handling of consecutive backslashes, escaped parameterized expressions and reserved delimiters remains to be specified before implementing the full grammar.

### 3.4 Composition

The future structured representation must support expression bodies containing sequences of literal text and other expressions. For example, a proposed weekday condition can contain an import or report:

```text
!on_wednesday(!import(schedule.md))
```

The example uses planned expressions, not currently available syntax. Relative imports resolve against the file containing the import. Imports may themselves contain expressions and imports. Detect cycles along the active import chain; repeated independent imports are valid.

A conditional emits only its selected body. Prefer evaluating only the selected body so inactive expressions perform no I/O, produce no side effects and emit no errors. If malformed syntax prevents recognition of a conditional's boundaries, recover what is possible and explain the failure rather than inventing a valid structure.

## 4. Inputs, time and history

For carryover, select the most recent valid daily-note file whose date is strictly earlier than the target date, regardless of the number of elapsed days. Select by parsed date, not arbitrary path ordering. Exclude unrelated filenames, conflict copies, invalid dates and the target note itself. An absent historical note on first use is an expected condition; a failed attempt to access existing historical data is a failure and must be explained.

It is up to discussion if regenerating a note uses the same rules or if it should use the note being regenerated as its own historical inputs. The latter would allow task cleanup mid-day and would support other incoming features such as single task import, where just the first task of another file is imported.

## 5. Failure and recovery semantics

### 5.1 Document-level contract

If a usable destination can be determined and written, Marmota should attempt to generate a daily note even if the template cannot be read, parsed or fully evaluated. Preserve useful unaffected content wherever possible. If recovery cannot produce any valid content, generate a minimal diagnostic note.

A user-relevant diagnostic should identify the operation or expression, cause when known, and resulting fallback or omission. Include useful source context where available. The precise Markdown format is not yet fixed.

| Situation | Expected behavior |
| --- | --- |
| Recoverable evaluation failure | Render an explanatory error at the expression's output location; continue independent expressions. |
| Recognizable malformed syntax | Recover the surrounding content and render an error where appropriate. |
| Unreadable template or unrecoverable parse | Produce a minimal diagnostic note, retaining recoverable content if possible. |
| Failed read of historical input | Continue with an appropriate fallback and visibly explain the failure. |
| No preceding note on first use | Render the documented empty-history behavior; do not misrepresent expected absence as an I/O error. |
| Failure to determine or write a destination | Report through the host; never claim that a daily note was successfully written. |

Logs and structured diagnostics may supplement the note, but must not be the sole channel for errors a user needs to see. CLI diagnostic output belongs on stderr when stdout is reserved for Markdown. A host-independent representation of errors should not depend on `println!` or editor notifications.

Use explicit error handling rather than discarding fallible results or blindly converting failures to defaults. Use Rust `Result` or another suitable typed representation internally; converting errors to user-visible text is a rendering decision, not a requirement to use strings as the internal error type.

### 5.2 File operations

Ordinary generation preserves an existing daily note. An explicit regeneration operation may replace it, with documented overwrite behavior and a recovery option for manual edits. Do not introduce automatic merging as a prerequisite for regeneration.

### 5.3 Preview

Dry-run evaluates using the same semantics as ordinary generation and writes the generated Markdown to stdout without creating or modifying any files. It must not create default configuration, templates, notes or symlinks. Document any behavior that cannot be identical to ordinary generation due to the absence of write effects.

## 6. Portability and Obsidian

First improve the native engine and language. Then remove platform-specific assumptions from shared code and support Windows alongside the existing Linux workflows. Additional platform claims require tests and documented support.

The Obsidian plugin should be a self-contained replacement for the built-in Daily Notes plugin. It should generate today's note automatically on startup, provide an open-today command and expose applicable settings. It must not spawn a separately installed Marmota CLI, require a separate Rust or Node.js installation, or depend on symlinks.

Validate in-process Rust integration and distribution before committing to a specific mechanism. Node-API and bundled WebAssembly are candidates, not established packaging choices. The obsidian plugin should work both on mobile and desktop

## 7. Engineering and contribution standards

Preserve the existing strict Clippy policy, automated CI and golden-file regression tests. Every user-visible bug fix should add a test reproducing the failure. Prioritize behavioral tests of invalid inputs and filesystem failures over a coverage percentage alone.

Keep contributions incremental. Document supported syntax and examples alongside changes. Provide a safe development workflow that does not operate on contributors' real notes.
