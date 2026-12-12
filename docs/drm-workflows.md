# DRM Workflow Architecture

**Status:** Design and implementation notes, 2026-12-09  
**Scope:** Authorized integration with Widevine and PlayReady SDK/CDM implementations and the organization's approved license services. This document does not specify raw content-key extraction or an alternative decryption path.

## Current implementation

The checked-out TypeScript/Bun branch is Widevine-only. PlayReady is not implemented, and there is no DRM-selection CLI option yet.

- `index.ts` orchestrates CLI input, media inspection, DRM processing, and output handling.
- `pssh.ts` invokes `mp4dump` and selects the Widevine SystemID (`edef8ba9-79d6-4ace-a3c8-27dcd51d21ed`). It does not select PlayReady initialization data.
- `pssh_decoder.ts` expects a Widevine-specific payload containing key-ID records and JSON beginning with `{"v"`. It is not a generic PSSH or PlayReady PRO parser.
- `key.ts` uses the workspace `node-widevine` implementation for the Widevine session and license exchange.
- `cmd.ts` currently accepts file, account, private-key, and client-ID options; it has no DRM selector.

The current parser must not be used on PlayReady data. A PlayReady PSSH carries different initialization data and requires a PlayReady-aware parser and SDK.

### Known security gap

The current `index.ts` prints the license identifier and session results, and writes sensitive DRM-related values to a sidecar log. This conflicts with the logging requirements below. Before distributing builds beyond a controlled test environment, remove those outputs or replace them with explicit redaction; do not attach unredacted logs to bug reports.

## Shared application workflow

Both routes should fit the same high-level application lifecycle while keeping DRM-specific parsing and session handling inside their respective adapters:

1. Accept a media file and validate that the requested DRM route is supported.
2. Inspect container metadata and identify the applicable protection system and initialization data.
3. Dispatch the initialization data to the matching DRM adapter. Reject unknown or mismatched systems with a clear diagnostic.
4. Let the official SDK/CDM create and manage its session using the provisioned client context.
5. Let the approved license service authorize the session and return its signed response to the SDK/CDM.
6. Use the vendor-supported playback or offline workflow for the authorized output. Keep protected session material inside the SDK/CDM boundary.
7. Write operational logs without credentials, license identifiers, license messages, or content keys.

The application should not infer that a request is valid merely because the container parser found a PSSH box. Container metadata discovery and license authorization are separate stages.

## Widevine route

### Existing route

The current implementation uses `mp4dump` to locate Widevine initialization data, then passes it through the Widevine-specific decoder and `node-widevine` session implementation. The user/account setup and application orchestration remain in `index.ts`; the DRM-specific request code is in `key.ts`.

The current Widevine decoder is tailored to the observed payload format. Keep it behind a Widevine adapter rather than extending it with PlayReady-specific conditions.

### Supported integration boundary

For an approved production integration, the Widevine adapter should:

- Accept only Widevine initialization data.
- Use the approved Widevine SDK/CDM and provisioned client context.
- Delegate session and license-message handling to that SDK/CDM.
- Return an authorization/session result to the application, not raw content keys.
- Use the vendor-supported streaming or offline mode selected by product requirements. These modes are not interchangeable; the application must not silently switch between them.

## PlayReady route

### Target workflow

PlayReady support is a new route, not a mode of the existing Widevine decoder:

1. Identify the PlayReady SystemID (`9a04f079-9840-4286-ab92-e65be0885f95`) in the media metadata.
2. Parse PlayReady initialization data with a PlayReady-aware parser or the approved SDK. PlayReady PRO records and WRMHEADER XML are not the Widevine JSON payload expected by `pssh_decoder.ts`.
3. Pass the parsed initialization data to the approved PlayReady SDK/CDM.
4. Let that SDK/CDM create the session and communicate with the organization's approved PlayReady license service.
5. Keep license-response processing and protected playback/offline handling inside the supported SDK/CDM workflow.
6. Return only non-secret status and diagnostic metadata to the application layer.

No PlayReady parser, SDK integration, license service configuration, or CLI option exists in the current branch. The workflow above is the target architecture, not a claim that the feature is already available.

## Differences

| Concern | Widevine | PlayReady |
| --- | --- | --- |
| Protection-system identifier | `edef8ba9-79d6-4ace-a3c8-27dcd51d21ed` | `9a04f079-9840-4286-ab92-e65be0885f95` |
| Initialization data | Widevine PSSH payload; current code expects its own Widevine-specific records and JSON | PlayReady PSSH/PRO and WRMHEADER data; requires a PlayReady-aware parser |
| Session implementation | Current workspace dependency is `node-widevine` | Must use an approved PlayReady SDK/CDM; none is currently integrated |
| License authorization | Widevine session is authorized by the configured Widevine service | PlayReady session must be authorized by the configured PlayReady service |
| Existing support | Partial, Widevine-only route in the TypeScript/Bun branch | Not implemented |
| Shared responsibility | CLI, file selection, route dispatch, safe diagnostics | CLI, file selection, route dispatch, safe diagnostics |

A shared interface should normalize application-level status and diagnostics, not DRM-specific initialization data or session internals.

## Workflow component comparison

| Workflow stage / component | Shared or route-specific | Widevine | PlayReady | Current status |
| --- | --- | --- | --- | --- |
| CLI and route dispatch | Shared | Select the Widevine adapter; currently implicit | Select the PlayReady adapter; proposed as `--drm playready` | No DRM selector exists yet |
| Container inspection | Shared parser, route-specific selection | `mp4dump` is used, but selection is hard-coded to the Widevine SystemID | The inspector must identify the PlayReady SystemID and provide its initialization data | Inspector exists; only Widevine selection is wired |
| Initialization-data parser | Route-specific | Existing `pssh_decoder.ts` handles the observed Widevine-specific payload | A PlayReady-aware parser or approved SDK must handle PlayReady PSSH/PRO/WRMHEADER data | Widevine-specific parser exists; PlayReady parser is absent |
| SDK/CDM session | Route-specific | Workspace currently uses `node-widevine` | Integrate an approved PlayReady SDK/CDM for target platforms | Widevine path exists; PlayReady is not integrated |
| Client provisioning | Route-specific | Use the provisioned Widevine client context expected by the selected SDK | Use the PlayReady client/device provisioning supported by its SDK and platform | Must be configured per DRM and environment |
| License-service adapter | Route-specific | Connect the Widevine SDK flow to the approved Widevine license service | Connect the PlayReady SDK flow to the approved PlayReady license service | Widevine request code exists; PlayReady configuration is absent |
| Playback or offline output | Shared application responsibility, route-specific SDK support | Use the Widevine SDK's supported mode and output path | Use the PlayReady SDK's supported mode and output path | Product requirements and platform support determine the mode |
| Diagnostics and tests | Shared | Redacted logs, Widevine fixtures, and approved test service | Redacted logs, PlayReady fixtures, and approved test service | Shared harness can be built; PlayReady fixtures/configuration are pending |

The application may share orchestration and diagnostics, but each DRM route needs its own initialization-data parser, SDK/CDM, client provisioning, and license-service configuration. A route selector alone does not provide support for the selected DRM.

## CLI and adapter design

Prefer one extensible option such as `--drm <widevine|playready>` over a one-off boolean flag. Keep `widevine` as the compatibility default until callers have migrated. Reject unsupported values and report when the selected route does not match the media's protection metadata.

A future adapter boundary can expose only non-secret operations, for example:

```typescript
export type DrmSystem = "widevine" | "playready";

export interface DrmAdapter {
  readonly system: DrmSystem;
  canHandle(initData: Uint8Array): boolean;
  inspect(initData: Uint8Array): ProtectionMetadata;
  openAuthorizedSession(input: SessionInput): Promise<AuthorizedSession>;
}
```

`AuthorizedSession` should represent an SDK/CDM-managed session. It should not expose content keys or provide an application-level raw-key export method. Keep Widevine and PlayReady parsers separate, even if they implement the same application interface.

## Error handling and diagnostics

Report errors by stage so support staff can distinguish local parsing from authorization and SDK failures:

- **Container inspection:** missing box, malformed box, or unsupported protection system.
- **Initialization-data parsing:** selected parser does not match the detected SystemID or input is malformed.
- **SDK/CDM setup:** missing or invalid provisioned client context, unsupported security level, or SDK initialization failure.
- **License authorization:** preserve the HTTP status and a sanitized service error code/message. A `401` or `403` indicates the service rejected the request; it does not by itself identify whether the cause is account policy, device policy, or request compatibility.
- **Output processing:** report the failing supported SDK or media pipeline stage without dumping protected session data.

Do not log passwords, tokens, `licenseUID`, private-key material, client identifiers, license request/response bodies, or content keys. Error reports should include a correlation ID and timestamp where available, plus the DRM system and stage.

## Test strategy

- Unit-test each metadata parser with sanitized, non-production fixtures for its own protection system.
- Test route dispatch for Widevine, PlayReady, unsupported systems, and mismatches between the selected route and detected metadata.
- Mock SDK and license-service boundaries for success, authorization denial, rate limiting, service errors, and malformed responses. Do not use production credentials in CI.
- Keep integration tests against the organization's approved test license environment, with test media and test accounts only.
- Verify logs are redacted and confirm that failures never serialize protected session material.
- Until the PlayReady SDK/CDM and approved test license environment are configured, PlayReady tests should report the route as unavailable rather than simulate a successful license flow.

## Implementation sequence

1. Confirm the organization's approved Widevine and PlayReady SDK/CDM packages, supported runtime targets, and test license environments.
2. Define the shared application-level adapter contract and preserve the existing Widevine route behind its adapter.
3. Add PlayReady metadata detection and parser tests using sanitized fixtures.
4. Integrate the approved PlayReady SDK/CDM and test service configuration without exposing protected session material to the application layer.
5. Add the `--drm` selector, mismatch handling, redacted diagnostics, and route-specific integration tests.
6. Update user-facing help and release notes only after both routes pass their approved test suites.
