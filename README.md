# Aetheras Rust Template

Starter kit for building Rust services at Aetheras. It scaffolds an HTTP API plus Temporal worker, wires in PostgreSQL, and ships a ready-to-run local stack via Docker Compose. Common tooling (Justfile tasks, formatting, linting) is preconfigured so you can start shipping features immediately.

## What you get

- HTTP server and worker binaries sharing a core crate
- Temporal + UI, PostgreSQL, and Adminer for local development
- Dockerfile and `compose.yaml` for build/test stacks
- `just` commands for build, run, worker, and dev stack orchestration

## Generate a new project

Install [cargo-generate](https://github.com/cargo-generate/cargo-generate)

```sh
cargo install cargo-generate
```

```sh
cargo generate --git git@github.com:aetheras-io/rust-template.git --name my-service
```

If you prefer HTTPS instead of SSH, use a personal access token (with `repo` scope) and supply it in the URL:

```sh
cargo generate --git https://github.com/aetheras-io/rust-template.git --name my-service
```

## Develop the template

Render a clean baseline and editable copy:

```sh
./dev/test.sh
```

Make changes in `target/demo_edit`, then inspect the generated patch:

```sh
./dev/diff.sh
```

Translate accepted changes back into the placeholder-aware template sources,
then re-render and verify the generated project with `just check` and
`just test`.

Generated services use Temporal Rust SDK 1.3.0. See `README.md.liquid` for the
Temporal test commands rendered into each project. The migration follows the
[0.8.0](https://github.com/temporalio/sdk-rust/releases/tag/v0.8.0),
[1.0.0](https://github.com/temporalio/sdk-rust/releases/tag/v1.0.0),
[1.1.0](https://github.com/temporalio/sdk-rust/releases/tag/v1.1.0),
[1.2.0](https://github.com/temporalio/sdk-rust/releases/tag/v1.2.0), and
[1.3.0](https://github.com/temporalio/sdk-rust/releases/tag/v1.3.0) release notes.
