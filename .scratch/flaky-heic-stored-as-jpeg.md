# Flaky: StoredImageTests.aHEICIsStoredAsJPEG hangs on the iOS simulator

Status: needs-triage

Exceeded the 60 s limit once in a full `make test-ios` (iPhone 15 Pro simulator, iOS 27); passed on the restart and in the run before. Just before the stall, ExtensionKit logged "Failed to terminate process … No such process found" five times, which points at ImageIO's out-of-process HEIC decoder rather than `StoredImage`.
