# Canvas stays blank after the WebGPU device is lost

Status: needs-triage
Spec: ../spec.md
**ADRs:** ADR-0015

`main.ts` acquires one `GPUDevice` and nothing watches `device.lost`. If the browser takes it away (driver reset, memory pressure), the Canvas, thumbnails and Export stop drawing until a reload. Every renderer holds GPU resources of that device, so recovering means building them again from a new one.
