---
name: notary-backend-sdk-integration
description: Use when integrating, calling, or reviewing the sdkwork-notary-backend-sdk SDK for the backend-api surface so that an agent installs the right language package, wires authentication, and calls generated resource operations correctly.
license: AGPL-3.0-or-later
allowed-tools: Read, Grep, Glob, Bash
owner: sdkwork-notary
module: sdkwork-notary-backend-sdk
standards: SDK_DOCUMENTATION_SPEC.md, SDK_SPEC.md, AGENT_SKILLS_SPEC.md
---

# sdkwork-notary-backend-sdk Integration

## When to use

Use this skill when a task installs, configures, calls, reviews, or troubleshoots the `sdkwork-notary-backend-sdk` SDK (`sdkwork-notary.backend`, `/backend/v3/api`) from application, service, or tooling code.

Do not use this skill for dependency-owned capabilities, for regenerating OpenAPI contracts, or for replacing missing methods with raw HTTP.

## Inputs

- `sdks/sdkwork-notary-backend-sdk/sdk-capabilities.json` — machine-readable operations, languages, dependencies, constraints
- `sdks/sdkwork-notary-backend-sdk/AGENTS.md` — integration rules and call pattern
- `sdks/sdkwork-notary-backend-sdk/README.md` — contract table and generated operation index
- Target repository bootstrap and credential wiring code

## Workflow

1. Read `sdks/sdkwork-notary-backend-sdk/sdk-capabilities.json` to confirm the authority, surface, auth modes, and target language package.
2. Pick the consumer package for the target language from the list below. Never import the `-generated-` transport package from application code.
   - TypeScript: `@sdkwork/notary-backend-sdk` — `npm install @sdkwork/notary-backend-sdk` (materialized)
   - Python: `sdkwork-notary-backend-sdk` — `pip install sdkwork-notary-backend-sdk` (declared)
   - Go: `github.com/sdkwork/sdkwork-notary-backend-sdk` — `go get github.com/sdkwork/sdkwork-notary-backend-sdk` (declared)
   - Java: `com.sdkwork:sdkwork-notary-backend-sdk` — `mvn dependency:get -Dartifact=com.sdkwork:sdkwork-notary-backend-sdk:LATEST` (declared)
   - Rust: `sdkwork-notary-backend-sdk` — `cargo add sdkwork-notary-backend-sdk` (declared)
3. Confirm the caller lives in a `backend-admin` package or trusted backend service before constructing this backend SDK client.
4. Call resource-style operation ids from the capability index (for example `client.<resource>.<action>(...)`); use `.raw` only when status, headers, or the full envelope are needed.
5. Map failures through `ProblemDetail` (`code`, `traceId`); never parse legacy string result codes or synthesize `traceId`/`X-Request-Id`.
6. If a capability is missing, extend the owning OpenAPI contract and regenerate; never patch `generated/`.

## Rules

- Follow `SDK_DOCUMENTATION_SPEC.md`, `SDK_SPEC.md`, and `AGENT_SKILLS_SPEC.md`.
- Do not edit generated transport output under `generated/` by hand.
- Do not send tenant selectors, manual auth headers, `X-Request-Id`, or client-generated trace ids.
- Do not copy dependency-owned operations into this SDK; use packages from `sdkDependencies`.
- This is a backend-admin SDK: never expose it from app or user-facing packages.
- Do not hard-code credentials, tokens, or environment-specific base URLs.

## Verification

Run from the repository root:

```bash
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

## Output

Report the chosen language package, the wired credential mechanism, the resource operations used, and the verification result for `sdkwork-notary-backend-sdk`. Leave generated code untouched and no new artifacts beyond the requested integration change.
