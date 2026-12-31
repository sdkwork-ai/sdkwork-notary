# SDKWork Notary Backend SDK

Operator SDK family for Notary management workflows.

- API authority: `sdkwork-notary.backend`
- API prefix: `/backend/v3/api`
- Owner: `sdkwork-notary`
- Dependency SDKs: `sdkwork-iam-backend-sdk`, `sdkwork-drive-backend-sdk`
- TypeScript package root: `@sdkwork/notary-backend-sdk`
- Package entry: `sdkwork-notary-backend-sdk-typescript/src/index.ts`
- Composed facade: `sdkwork-notary-backend-sdk-typescript/composed/index.ts`

Backend SDK consumers manage notary enablement, Merchandise-backed matter definitions, and case workflow. IAM member, role, position, department, Merchandise SPU/SKU, Order checkout/order items, Payment execution, and Drive space/node capabilities remain owner-domain concerns; this SDK exposes only Notary orchestration. The package root exports the generated backend client, generated types, and the composed `createNotaryBackendApi` management facade.

<!-- sdkwork:sdk-docs:start -->
<!-- sdkwork-docs:hash=7ae4608fb0819ede610db189d3089d3c3224f68c32c8bb4fb50a0962a16183be template=1 -->
## SDK Capability Reference (Generated)

> Generated from `sdk-manifest.json`, `specs/component.spec.json`, and the family OpenAPI contract by `sdkwork-specs/tools/sync-sdk-docs.mjs`. Do not edit this block by hand; run the sync command after regenerating the SDK.

### Contract

| Fact | Value |
| --- | --- |
| Title | SDKWork Notary Backend API SDK |
| SDK family | `sdkwork-notary-backend-sdk` |
| SDK owner | `sdkwork-notary` |
| API authority | `sdkwork-notary.backend` |
| Surface | `backend-api` |
| API prefix | `/backend/v3/api` |
| Protocol | `http-openapi` |
| Auth | dual-token |
| Primary client | `see generated README` |
| License | `AGPL-3.0-or-later` |

### Resource Operations

| Resource | Action | HTTP | Auth | Call path | Summary |
| --- | --- | --- | --- | --- | --- |
| `notary.organizationProfiles` | `list` | `GET /backend/v3/api/notary/organization_profiles` | dual-token | `notary.organizationProfiles.list` | List notary organization profiles |
| `notary.organizationProfiles` | `create` | `POST /backend/v3/api/notary/organization_profiles` | dual-token | `notary.organizationProfiles.create` | Open notary business for an enterprise-verified organization |
| `notary.organizationProfiles` | `retrieve` | `GET /backend/v3/api/notary/organization_profiles/{organizationProfileId}` | dual-token | `notary.organizationProfiles.retrieve` | Retrieve a notary organization profile |
| `notary.organizationProfiles` | `update` | `PATCH /backend/v3/api/notary/organization_profiles/{organizationProfileId}` | dual-token | `notary.organizationProfiles.update` | Update notary organization profile settings or status |
| `notary.matters.management` | `list` | `GET /backend/v3/api/notary/matters` | dual-token | `notary.matters.management.list` | List SKU-backed notary matters |
| `notary.matters` | `create` | `POST /backend/v3/api/notary/matters` | dual-token | `notary.matters.create` | Create a notary matter through the Merchandise one-SPU/one-SKU model |
| `notary.matters` | `update` | `PATCH /backend/v3/api/notary/matters/{skuId}` | dual-token | `notary.matters.update` | Update a SKU-backed notary matter |
| `notary.cases.management` | `list` | `GET /backend/v3/api/notary/cases` | dual-token | `notary.cases.management.list` | List notary cases for operators |
| `notary.cases.management` | `retrieve` | `GET /backend/v3/api/notary/cases/{caseId}` | dual-token | `notary.cases.management.retrieve` | Retrieve operator notary case detail |
| `notary.cases.assignments` | `create` | `POST /backend/v3/api/notary/cases/{caseId}/assignments` | dual-token | `notary.cases.assignments.create` | Assign an IAM organization member to a notary case |
| `notary.cases.assignments` | `delete` | `DELETE /backend/v3/api/notary/cases/{caseId}/assignments/{assignmentId}` | dual-token | `notary.cases.assignments.delete` | Release a case assignment |
| `notary.staff` | `list` | `GET /backend/v3/api/notary/staff` | dual-token | `notary.staff.list` | List IAM organization members enabled for notary business |
| `notary.reports.caseSummary` | `retrieve` | `GET /backend/v3/api/notary/reports/case_summary` | dual-token | `notary.reports.caseSummary.retrieve` | Retrieve notary case summary report |

### Language Packages

| Language | Package | Install | Workspace | Status |
| --- | --- | --- | --- | --- |
| TypeScript | `@sdkwork/notary-backend-sdk` | `npm install @sdkwork/notary-backend-sdk` | `sdkwork-notary-backend-sdk-typescript` | materialized |
| Python | `sdkwork-notary-backend-sdk` | `pip install sdkwork-notary-backend-sdk` | `sdkwork-notary-backend-sdk-python` | declared |
| Go | `github.com/sdkwork/sdkwork-notary-backend-sdk` | `go get github.com/sdkwork/sdkwork-notary-backend-sdk` | `sdkwork-notary-backend-sdk-go` | declared |
| Java | `com.sdkwork:sdkwork-notary-backend-sdk` | `mvn dependency:get -Dartifact=com.sdkwork:sdkwork-notary-backend-sdk:LATEST` | `sdkwork-notary-backend-sdk-java` | declared |
| Rust | `sdkwork-notary-backend-sdk` | `cargo add sdkwork-notary-backend-sdk` | `sdkwork-notary-backend-sdk-rust` | declared |

### Dependency SDKs

| Dependency workspace | Role | API authority | API prefix | Packages |
| --- | --- | --- | --- | --- |
| `sdkwork-iam-backend-sdk` | appbase-backend-management-capability | `sdkwork-iam-backend-api` | `/backend/v3/api` | go: github.com/sdkwork/sdkwork-iam-backend-sdk; java: com.sdkwork:sdkwork-iam-backend-sdk; python: sdkwork-iam-backend-sdk; rust: sdkwork-iam-backend-sdk; ty... |
| `sdkwork-drive-backend-sdk` | drive-backend-management-capability | `sdkwork-drive.backend` | `/backend/v3/api` | go: github.com/sdkwork/sdkwork-drive-backend-sdk; java: com.sdkwork:sdkwork-drive-backend-sdk; python: sdkwork-drive-backend-sdk; rust: sdkwork-drive-backend... |

### Agent And Machine Entrypoints

- [AGENTS.md](AGENTS.md) — agent integration guide
- [sdk-capabilities.json](sdk-capabilities.json) — machine-readable capability index
- [notary-backend-sdk-integration/SKILL.md](skills/notary-backend-sdk-integration/SKILL.md) — integration skill (declared in [skills/README.md](skills/README.md))
- Generated language READMEs: `sdkwork-notary-backend-sdk-typescript/generated/server-openapi/README.md`

### Regenerate And Verify

Run from the repository root:

```bash
node sdks/sdkwork-notary-backend-sdk/bin/generate-sdk.mjs
node ../sdkwork-specs/tools/sync-sdk-docs.mjs --repo .
node ../sdkwork-specs/tools/check-sdk-docs-standard.mjs --repo .
```

### License

`AGPL-3.0-or-later` — see repository [LICENSE](../../LICENSE).
<!-- sdkwork:sdk-docs:end -->
