# Flaky: webdav::tests::connecting_to_a_server_that_is_no_webdav_server_is_not_webdav

Status: needs-triage

Failed once in `make check` (`assertion left == right failed`, crates/cloud/src/webdav.rs:383) while reviewing lists-and-sort; passed in 7 reruns and in `make test`. Uses an `rclone serve http` server, so likely a startup race. No change to `crates/cloud` was involved.
