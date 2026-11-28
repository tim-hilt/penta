# 11: CGI fetch script in the web image

Spec: .scratch/bookmarks/spec.md
**ADRs:** ADR-0018, ADR-0033

**Status:** done

**Blocked by:** None (can start immediately)

**What to build:** The web app's Docker image serves a CGI script, run by BusyBox `httpd`, at a path on its own origin. Given an Address, it downloads the page or image with BusyBox `wget` and returns it. It refuses:
- schemes other than `http` and `https`
- hosts that resolve to private, loopback, link-local or LAN ranges (IPv4 and IPv6); it follows redirects itself and checks every hop
- downloads over a size or time cap
- content types other than HTML and images

Refusals answer with a status and a short reason the web app can show. `docs/deploy.md` mentions the endpoint.

- [x] A test runs the script against a local HTTP server: each refusal, a redirect to a private address, and a successful HTML and image download
- [x] The test runs in CI where the image is built
- [x] The image size grows by no more than the script
  (the base is now full BusyBox: ~0.9 MB instead of 69 KB, as the script needs sh, nc, ssl_client)
- [x] `make check` passes
