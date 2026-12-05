# 01: Core: the Disk File exchange

Spec: .scratch/disk-files/spec.md
**ADRs:** ADR-0040, ADR-0011, ADR-0019, ADR-0009, ADR-0007, ADR-0014

**What to build:** The core decides one exchange between a Drawing and its Disk File without any I/O: given the app copy's bytes, the Disk File's bytes (or none) and the bytes at the last exchange, it says what the app copy becomes, what to write to the Disk File, what the new last-exchanged bytes are, or that the tie has ended. Both clients can call it.

**Blocked by:** None (can start immediately)

**Status:** ready-for-agent

- [ ] Nothing changed on either side: nothing is written
- [ ] Only the app copy changed: it is written to the Disk File as is
- [ ] Only the Disk File changed: it becomes the app copy, nothing is written to the Disk File
- [ ] Both changed: merged per Element with the existing Drawing merge, `appState` against the last-exchanged bytes; each side gets the result only if it differs
- [ ] No last-exchanged bytes (first exchange after Open or Save As) behaves as the merge does without a base
- [ ] Disk File gone: the tie has ended, the app copy is untouched
- [ ] Disk File not a Drawing: reported as such, nothing is overwritten
- [ ] A Disk File without the Drawing's Item ID gets it written once; with no Scene change otherwise, the bytes written are the app's usual format
- [ ] Tests live in the Rust source file beside the merge tests
- [ ] Exposed through UniFFI to Swift and through the wasm bindings to the web app
