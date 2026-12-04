# 19: `CloudBacking.runStep` got more complex

Spec: .scratch/cq-hotspots/spec.md
**ADRs:** ADR-0016

**What to build:** `web/src/cloud/CloudBacking.ts` `runStep` cognitive went from 30 to 36 after the sync-folder work. Split it without touching the protocol `answer` dispatch (left alone by the spec). Also `TransformGesture::resize_many` is still at 37 (was 49); see whether more of it can move into the shared box rule.

**Blocked by:** none

**Status:** needs-triage

- [ ] `runStep` cognitive below its baseline of 30
