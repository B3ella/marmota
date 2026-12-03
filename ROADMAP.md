# Marmota Roadmap

Marmota aims to become a dependable, editor-independent templating engine for dynamic daily notes.

Our priorities, in order, are reliability, template architecture and composability, multiplatform support, and a self-contained Obsidian integration. Simplicity and user control over documents guide every stage.

## 1. Near term — Dependable daily notes

- Improve installation, configuration and documentation.
- Improve correctness and protect existing user files.
- Generate useful daily notes even when templates contain errors.
- Surface meaningful errors directly in generated documents.
- Support template previews and regeneration.
- Improve automated releases and regression testing where they support a dependable user experience.
- Make the documentation up to date with the program functionalities.


## 2. Next — A composable template language

- Establish a structured representation for template parsing and evaluation.
- Support nested template expressions.
- Introduce consistent expression escaping.
- Enable reusable template fragments through imports.
- Establish documented and predictable evaluation semantics.
- Expand date-based and historical template capabilities where they serve real workflows.

## 3. Later — A portable templating engine

- Expose a reusable Rust library.
- Improve cross-platform support, starting with Windows alongside Linux.
- Separate editor-specific behavior from the templating engine.
- Provide consistent functionality across supported hosts.

## 4. Subsequently — Obsidian and an open ecosystem

- Provide a self-contained Obsidian integration that replaces the built-in Daily Notes workflow.
- Establish stable integration boundaries where actual usage justifies them.


## Development principles

- The generated document is the user interface.
- A partially generated daily note is preferable to no daily note.
- Failures that matter to users must be written to the daily note.
- Markdown remains readable and usable independently of Marmota.
- Supporting functionality serves the templating experience.
- Complexity must be justified by concrete requirements.

Reliability and documentation comes before expanding functionality.

This roadmap describes the project's direction rather than fixed release commitments. Implementation details and progress are tracked through [GitHub issues](https://github.com/B3ella/marmota/issues) and milestones. See the [design document](DESIGN.md) for the intended behavior and architectural principles.

Community feedback and contributions are welcome.
