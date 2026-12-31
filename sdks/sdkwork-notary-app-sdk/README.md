# SDKWork Notary App SDK

User-facing SDK family for Notary workflows.

- API authority: `sdkwork-notary.app`
- API prefix: `/app/v3/api`
- Owner: `sdkwork-notary`
- Dependency SDKs: `sdkwork-iam-app-sdk`, `sdkwork-drive-app-sdk`
- TypeScript package root: `@sdkwork/notary-app-sdk`
- Package entry: `sdkwork-notary-app-sdk-typescript/src/index.ts`
- Composed facade: `sdkwork-notary-app-sdk-typescript/composed/index.ts`

The generated transport must include only Notary-owned paths. Matter definitions, checkout, order items, and payment execution remain behind Notary's owner-domain orchestration; file listing, node metadata, and download packages are delegated to Drive through the composed facade. The package root exports the generated client, generated types, and the composed `createNotaryApi` workflow facade for application integration.

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=589609f4554b9a25cb7bf070d6eef14bcef5875fd502f7cab45f42d23fca21f7 template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | SDKWork Notary App API SDK |
| SDK family | `sdkwork-notary-app-sdk` |
| SDK owner | `sdkwork-notary` |
| API authority | `sdkwork-notary.app` |
| Surface | `app-api` |
| API prefix | `/app/v3/api` |
| Protocol | `http-openapi` |
| Auth | dual-token |
| Primary client | `see generated README` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

| Resource | Action | HTTP | Auth | Call path | Summary |
| --- | --- | --- | --- | --- | --- |
| `notary.access` | `retrieve` | `GET /app/v3/api/notary/access` | dual-token | `notary.access.retrieve` | Retrieve current notary business access |
| `notary.matters` | `list` | `GET /app/v3/api/notary/matters` | dual-token | `notary.matters.list` | List active SKU-backed notary matters |
| `notary.cases` | `list` | `GET /app/v3/api/notary/cases` | dual-token | `notary.cases.list` | List notary cases |
| `notary.cases` | `create` | `POST /app/v3/api/notary/cases` | dual-token | `notary.cases.create` | Create a notary case through Order checkout and a Drive notary folder |
| `notary.cases` | `retrieve` | `GET /app/v3/api/notary/cases/{caseId}` | dual-token | `notary.cases.retrieve` | Retrieve a notary case |
| `notary.cases` | `update` | `PATCH /app/v3/api/notary/cases/{caseId}` | dual-token | `notary.cases.update` | Update mutable notary case fields |
| `notary.cases.acceptances` | `create` | `POST /app/v3/api/notary/cases/{caseId}/acceptances` | dual-token | `notary.cases.acceptances.create` | Accept a paid, non-terminal notary case |
| `notary.cases.rejections` | `create` | `POST /app/v3/api/notary/cases/{caseId}/rejections` | dual-token | `notary.cases.rejections.create` | Reject a notary case |
| `notary.cases.completions` | `create` | `POST /app/v3/api/notary/cases/{caseId}/completions` | dual-token | `notary.cases.completions.create` | Complete a notary case |
| `notary.cases.parties` | `list` | `GET /app/v3/api/notary/cases/{caseId}/parties` | dual-token | `notary.cases.parties.list` | List parties for a case |
| `notary.cases.parties` | `create` | `POST /app/v3/api/notary/cases/{caseId}/parties` | dual-token | `notary.cases.parties.create` | Create a party for a case |
| `notary.cases.parties` | `update` | `PATCH /app/v3/api/notary/cases/{caseId}/parties/{partyId}` | dual-token | `notary.cases.parties.update` | Update party information |
| `notary.cases.parties` | `delete` | `DELETE /app/v3/api/notary/cases/{caseId}/parties/{partyId}` | dual-token | `notary.cases.parties.delete` | Remove a party from a case |
| `notary.cases.parties.signatures` | `create` | `POST /app/v3/api/notary/cases/{caseId}/parties/{partyId}/signatures` | dual-token | `notary.cases.parties.signatures.create` | Attach a Drive-backed signature node to a party |
| `notary.cases.parties.videoInvites` | `create` | `POST /app/v3/api/notary/cases/{caseId}/parties/{partyId}/video_invites` | dual-token | `notary.cases.parties.videoInvites.create` | Create a video verification invite for a notary party |
| `notary.cases.parties.signatureInvites` | `create` | `POST /app/v3/api/notary/cases/{caseId}/parties/{partyId}/signature_invites` | dual-token | `notary.cases.parties.signatureInvites.create` | Create a mobile signature invite for a notary party |
| `notary.cases.files` | `list` | `GET /app/v3/api/notary/cases/{caseId}/files` | dual-token | `notary.cases.files.list` | List Drive-backed files in a notary case folder |
| `notary.cases.files` | `create` | `POST /app/v3/api/notary/cases/{caseId}/files` | dual-token | `notary.cases.files.create` | Attach a Drive node to a notary case through Drive node properties |
| `notary.cases.downloadPackages` | `create` | `POST /app/v3/api/notary/cases/{caseId}/download_packages` | dual-token | `notary.cases.downloadPackages.create` | Create a Drive-backed download package for case files |
| `notary.cases.events` | `list` | `GET /app/v3/api/notary/cases/{caseId}/events` | dual-token | `notary.cases.events.list` | List case timeline events |
| `notary.staff` | `list` | `GET /app/v3/api/notary/staff` | dual-token | `notary.staff.list` | List IAM organization members enabled for notary business |
| `notary.cases.assignments` | `create` | `POST /app/v3/api/notary/cases/{caseId}/assignments` | dual-token | `notary.cases.assignments.create` | Assign an IAM organization member to a notary case |
| `notary.dashboard.statistics` | `retrieve` | `GET /app/v3/api/notary/dashboard/statistics` | dual-token | `notary.dashboard.statistics.retrieve` | Retrieve notary dashboard statistics |
| `notary.reports.monthly` | `retrieve` | `GET /app/v3/api/notary/reports/monthly` | dual-token | `notary.reports.monthly.retrieve` | Download monthly business report |

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/notary-app-sdk` | `npm install @sdkwork/notary-app-sdk` | `sdkwork-notary-app-sdk-typescript` | materialized |
| Python | `sdkwork-notary-app-sdk` | `pip install sdkwork-notary-app-sdk` | `sdkwork-notary-app-sdk-python` | declared |
| Go | `github.com/sdkwork/sdkwork-notary-app-sdk` | `go get github.com/sdkwork/sdkwork-notary-app-sdk` | `sdkwork-notary-app-sdk-go` | declared |
| Java | `com.sdkwork:sdkwork-notary-app-sdk` | `mvn dependency:get -Dartifact=com.sdkwork:sdkwork-notary-app-sdk:LATEST` | `sdkwork-notary-app-sdk-java` | declared |
| Rust | `sdkwork-notary-app-sdk` | `cargo add sdkwork-notary-app-sdk` | `sdkwork-notary-app-sdk-rust` | declared |

### Dependency SDKs

| Dependency workspace | Role | API authority | API prefix | Packages |
| --- | --- | --- | --- | --- |
| `sdkwork-iam-app-sdk` | appbase-app-capability | `sdkwork-iam-app-api` | `/app/v3/api` | go: github.com/sdkwork/sdkwork-iam-app-sdk; java: com.sdkwork:sdkwork-iam-app-sdk; python: sdkwork-iam-app-sdk; rust: sdkwork-iam-app-sdk; typescript: @sdkwo... |
| `sdkwork-drive-app-sdk` | drive-app-capability | `sdkwork-drive.app` | `/app/v3/api` | go: github.com/sdkwork/sdkwork-drive-app-sdk; java: com.sdkwork:sdkwork-drive-app-sdk; python: sdkwork-drive-app-sdk; rust: sdkwork-drive-app-sdk; typescript... |

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [notary-app-sdk-integration/SKILL.md](skills/notary-app-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))
- Generated language READMEs: `sdkwork-notary-app-sdk-typescript/generated/server-openapi/README.md`

### Regenerate And Verify

Run from the repository root:

```bash
node sdks/sdkwork-notary-app-sdk/bin/generate-sdk.mjs
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
