# EdgeZero 1.1 release target amendment

Date: 2026-12-23.
Issue: [#284](https://github.com/IABTechLab/auctioneer/issues/284).
Implementation: [#289](https://github.com/IABTechLab/auctioneer/pull/289), stacked on #287.

The user requested "please use latest edgezero release". The official latest
stable release observed on 2026-12-23 is [v1.1.0](https://github.com/IABTechLab/edgezero/releases/tag/v1.1.0),
published at 00:52:41 UTC. The official lightweight tag resolves to
`bdda74c12e2a17390cf5104536a5643d769d6bf9`. GitHub's release/tag endpoints and
a separate fetch of the official tag agreed. The release is neither a draft nor
a prerelease. These observations select a fixed release, not a floating branch.

This amends only the requested SDK target in the
[approved upgrade design](2026-12-17-edgezero101-dependency-upgrade-design.md)
and its implementation plan. Existing compatibility and Rust packaging
amendments remain in force. Rust is still owned by .tool-versions; workspace
dependencies and Cargo.lock remain their respective sources of truth.

## Migration

Change all six workspace SDK declarations to the official v1.1.0 tag without
changing their feature forwarding or default-feature policy. Resolve every
selected SDK package to this one source:

```text
git+https://github.com/IABTechLab/edgezero?tag=v1.1.0#bdda74c12e2a17390cf5104536a5643d769d6bf9
```

Update active acquisition/CI, resource-profile and qualification identities
together. Current-source validation must reject the previous SDK source.
Historical resource readers must continue accepting correctly bound official
v1.0.1, v1.0.0 and previously supported immutable revision evidence, each using
its own matching frozen manifest and lock. Preserve all malformed, moved,
duplicate, mixed, foreign and mismatched source refusals; add explicit previous
release historical acceptance/current rejection controls.

Keep historical captures, inventory, prior layouts and execution receipts
unchanged. Add current supersession/evidence rather than replacing their SDK
labels or implying execution at the new source. Source identity checks are not
a substitute for independent layout or allocation witnesses.

The official release changes custom CLI Adapter return types, but Auctioneer
does not implement that trait. Its public CLI wrappers retain their existing
return signatures. Adapt actual compiler-discovered incompatibilities within the
existing boundaries; do not introduce an adapter abstraction or new command.
Existing default-based CLI argument construction must retain its meaning.

The SDK adds typed configuration-validation failures whose public response
omits raw field paths and validator messages. Preserve fail-closed HTTP behavior
and application-owned safe diagnostics. Verify the actual runtime error boundary
and its adjacent existing cases; do not register a new diagnostics framework
merely to expose information removed upstream. Keep deserialization and missing
secret behavior distinct.

Application events, request timing, delivery compression and outbound
public-destination opt-ins are not enabled by this upgrade. Keep current
configuration ownership and endpoint safety. No provider resource is provisioned,
and no operator state is migrated.

## Dependency boundaries

Retain the original dated registry cutoff, immutable implementation baseline and
current-yanked checks. The two SDK manifests have unchanged exact registry pins;
that is source evidence, not a claim that Cargo's selected registry graph is
unchanged. Update only the SDK source initially, inspect the actual lock delta
and normal/build feature graphs, and retain existing registry versions wherever
compatible. Any required newer registry selection or new structural
compatibility design returns to planning review before adoption. Do not run a
blanket update that silently moves the agreed cutoff.

Recheck the original decoder tuple, TLS backend and optional-store boundaries,
chrono/time placement, SDK constraints and held releases against the actual
resolved graph. Do not assume prior package counts or transfer old head-bound
results. Preserve workload limits, ceilings, independent oracles, source watches,
strict lints and all existing required workflow steps.

## Evidence and completion

Run focused current/historical SDK and codec identity controls, affected
configuration/outbound contracts, Axum resource-profile contracts, qualification
public contracts and the Rust Fastly helper. Verify dispatch counts and required
features. Run formatting and strict checks for changed targets. The existing
complete CI matrix owns the remaining native/compiler/provider/guest acceptance;
inspect actual current-head steps and artifacts rather than inferring success
from compilation or an earlier run.

Both previously authorized live IAB refreshes are spent. No additional refresh
or request is authorized here. Preserve the user's accepted exact historical
v224 archive exception and original failed byte comparison. Independently audit
final-source/dependency correspondence for maintenance TLS; if it cannot be
established, report that requirement as blocked rather than claiming new-head
execution.

The user's preceding "continue" applies to the previously presented narrow
rebase ancestry mapping: original `b98824b3914cd487ca18f6354ae17091265e2388`
to correspondent `2e9b1734b1ac3b8a024013658c0f6059f543d7d9`. The retained
proposal SHA-256 is `1d1036022781b7d0cf5785498834d43c92c964538bec72604e7fa21dec955427`;
its proof SHA-256 is `2ebed7e98201f404a86ac7004d306ee4f50915842e9545aa6185e464b39742a6`.
Preserve the original baseline and original failed ancestry result. Apply only the independently verified correspondent mapping,
with original baseline lock comparisons, exact source/input equality outside the
four pinned governance documents, mapped ancestry, and fail-closed identity
checks. This does not authorize rewriting history or relaxing another gate.

Publish the SDK revision and updated evidence in the existing PR, then complete
fresh final dependency/source guards and the current-head CI handoff. Preserve
Python-free Fastly commands. Keep #284 open under the existing Refs exception.
No merge, formal approval, comment resolution, issue closure or deployment is
authorized by this target request.
