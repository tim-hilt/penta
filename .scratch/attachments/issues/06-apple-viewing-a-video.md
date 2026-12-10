# 06: Apple: viewing a Video

Spec: .scratch/attachments/spec.md
**ADRs:** ADR-0044, ADR-0028

**What to build:** The user checks a Video is the right one. In a Description or Body a Video shows as its first frame with a play button and its length; tapping it plays it full screen with AVKit's native controls, and closing returns to where they were. Backspace removes it as one block. A Video whose file isn't on this Device yet shows a placeholder, as an Image does.

**Blocked by:** 03

**Status:** ready-for-agent

- [ ] First frame made off the main thread with `AVAssetImageGenerator`, cached per reference, without loading the file into memory
- [ ] Length shown on the first frame
- [ ] Tap presents the full-screen player; dismissing returns to the editor
- [ ] Backspace removes the Video block whole; its file is released as an Image's is
- [ ] Missing file shows a placeholder
- [ ] UI test: a Task with a Video shows the first frame, and tapping it presents the player
